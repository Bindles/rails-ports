use chrono::{DateTime, NaiveDate, NaiveDateTime, TimeZone, Utc};

use crate::text::{
    param, parse_content_line, split_unescaped, unescape_text, unfold_lines, ContentLine,
};
use crate::{Alarm, Calendar, DateTimeSpec, Event, IcalError, Property, Todo, Trigger};

struct RawComponent {
    name: String,
    props: Vec<ContentLine>,
    children: Vec<RawComponent>,
}

pub(crate) fn parse_calendar(input: &str) -> Result<Calendar, IcalError> {
    if input.trim().is_empty() {
        return Err(IcalError::MissingCalendar);
    }
    let logical = unfold_lines(input)?;
    let mut roots: Vec<RawComponent> = Vec::new();
    let mut stack: Vec<RawComponent> = Vec::new();

    for line in logical {
        let parsed = parse_content_line(&line)?;
        if parsed.name == "BEGIN" {
            let name = parsed.value.trim().to_ascii_uppercase();
            if name.is_empty() {
                return Err(IcalError::MalformedLine(line));
            }
            stack.push(RawComponent {
                name,
                props: Vec::new(),
                children: Vec::new(),
            });
        } else if parsed.name == "END" {
            let name = parsed.value.trim().to_ascii_uppercase();
            match stack.pop() {
                Some(open) if open.name == name => match stack.last_mut() {
                    Some(parent) => parent.children.push(open),
                    None => roots.push(open),
                },
                Some(_) => return Err(IcalError::MismatchedEnd(name)),
                None => return Err(IcalError::MismatchedEnd(name)),
            }
        } else {
            match stack.last_mut() {
                Some(current) => current.props.push(parsed),
                None => {
                    return Err(IcalError::MalformedLine(format!(
                        "property outside component: {line}"
                    )))
                }
            }
        }
    }

    if let Some(open) = stack.last() {
        return Err(IcalError::Unterminated(open.name.clone()));
    }

    let root = roots
        .into_iter()
        .find(|component| component.name == "VCALENDAR")
        .ok_or(IcalError::MissingCalendar)?;
    build_calendar(root)
}

fn build_calendar(root: RawComponent) -> Result<Calendar, IcalError> {
    let mut calendar = Calendar::new();
    let mut seen_prodid = false;
    let mut seen_version = false;

    for child in root.children {
        match child.name.as_str() {
            "VEVENT" => calendar.events.push(build_event(child)?),
            "VTODO" => calendar.todos.push(build_todo(child)?),
            // VTIMEZONE, VJOURNAL, VFREEBUSY and unknown components are skipped.
            _ => {}
        }
    }

    for prop in root.props {
        match prop.name.as_str() {
            "PRODID" => {
                if !seen_prodid {
                    calendar.prodid = unescape_text(prop.value.trim());
                    seen_prodid = true;
                }
            }
            "VERSION" => {
                if !seen_version {
                    let value = prop.value.trim();
                    if !value.is_empty() {
                        calendar.version = value.to_string();
                    }
                    seen_version = true;
                }
            }
            "CALSCALE" => {
                if calendar.calscale.is_none() && !prop.value.trim().is_empty() {
                    calendar.calscale = Some(prop.value.trim().to_string());
                }
            }
            "METHOD" => {
                if calendar.method.is_none() && !prop.value.trim().is_empty() {
                    calendar.method = Some(prop.value.trim().to_string());
                }
            }
            _ => calendar.custom.push(custom_property(prop)),
        }
    }
    Ok(calendar)
}

fn custom_property(prop: ContentLine) -> Property {
    Property {
        name: prop.name,
        params: prop.params,
        value: prop.value,
    }
}

fn build_event(comp: RawComponent) -> Result<Event, IcalError> {
    let mut uid = None;
    let mut summary = None;
    let mut description = None;
    let mut location = None;
    let mut start: Option<DateTimeSpec> = None;
    let mut end: Option<DateTimeSpec> = None;
    let mut duration = None;
    let mut dtstamp = None;
    let mut created = None;
    let mut last_modified = None;
    let mut sequence = None;
    let mut status = None;
    let mut url = None;
    let mut rrule = None;
    let mut categories = Vec::new();
    let mut exdates = Vec::new();
    let mut alarms = Vec::new();
    let mut custom = Vec::new();

    for prop in comp.props {
        match prop.name.as_str() {
            "UID" => {
                if uid.is_none() {
                    uid = Some(unescape_text(&prop.value));
                }
            }
            "SUMMARY" => {
                if summary.is_none() {
                    summary = Some(unescape_text(&prop.value));
                }
            }
            "DESCRIPTION" => {
                if description.is_none() {
                    description = Some(unescape_text(&prop.value));
                }
            }
            "LOCATION" => {
                if location.is_none() {
                    location = Some(unescape_text(&prop.value));
                }
            }
            "DTSTART" => {
                if start.is_none() {
                    start = Some(parse_datetime(prop.value.trim(), &prop.params)?);
                }
            }
            "DTEND" => {
                if end.is_none() {
                    end = Some(parse_datetime(prop.value.trim(), &prop.params)?);
                }
            }
            "DURATION" => {
                if duration.is_none() {
                    duration = Some(prop.value.trim().to_string());
                }
            }
            "DTSTAMP" => {
                if dtstamp.is_none() {
                    dtstamp = Some(parse_utc_value(prop.value.trim())?);
                }
            }
            "CREATED" => {
                if created.is_none() {
                    created = Some(parse_utc_value(prop.value.trim())?);
                }
            }
            "LAST-MODIFIED" => {
                if last_modified.is_none() {
                    last_modified = Some(parse_utc_value(prop.value.trim())?);
                }
            }
            "SEQUENCE" => {
                if sequence.is_none() {
                    sequence = Some(parse_u32_property("SEQUENCE", prop.value.trim())?);
                }
            }
            "STATUS" => {
                if status.is_none() && !prop.value.trim().is_empty() {
                    status = Some(prop.value.trim().to_string());
                }
            }
            "URL" => {
                if url.is_none() && !prop.value.trim().is_empty() {
                    url = Some(prop.value.trim().to_string());
                }
            }
            "RRULE" => {
                if rrule.is_none() && !prop.value.trim().is_empty() {
                    rrule = Some(prop.value.trim().to_string());
                }
            }
            "CATEGORIES" => {
                for piece in split_unescaped(&prop.value, ',') {
                    let piece = piece.trim();
                    if !piece.is_empty() {
                        categories.push(unescape_text(piece));
                    }
                }
            }
            "EXDATE" => {
                for piece in split_unescaped(&prop.value, ',') {
                    let piece = piece.trim();
                    if !piece.is_empty() {
                        exdates.push(parse_datetime(piece, &prop.params)?);
                    }
                }
            }
            _ => custom.push(custom_property(prop)),
        }
    }

    for child in comp.children {
        if child.name == "VALARM" {
            alarms.push(build_alarm(child)?);
        }
    }

    let start = start.ok_or(IcalError::MissingStart)?;
    Ok(Event {
        uid,
        summary,
        description,
        location,
        start,
        end,
        duration,
        dtstamp,
        created,
        last_modified,
        sequence,
        status,
        categories,
        url,
        rrule,
        exdates,
        alarms,
        custom,
    })
}

fn build_todo(comp: RawComponent) -> Result<Todo, IcalError> {
    let mut uid = None;
    let mut summary = None;
    let mut description = None;
    let mut due = None;
    let mut start = None;
    let mut status = None;
    let mut percent_complete = None;
    let mut completed = None;
    let mut priority = None;
    let mut rrule = None;
    let mut custom = Vec::new();

    for prop in comp.props {
        match prop.name.as_str() {
            "UID" => {
                if uid.is_none() {
                    uid = Some(unescape_text(&prop.value));
                }
            }
            "SUMMARY" => {
                if summary.is_none() {
                    summary = Some(unescape_text(&prop.value));
                }
            }
            "DESCRIPTION" => {
                if description.is_none() {
                    description = Some(unescape_text(&prop.value));
                }
            }
            "DUE" => {
                if due.is_none() {
                    due = Some(parse_datetime(prop.value.trim(), &prop.params)?);
                }
            }
            "DTSTART" => {
                if start.is_none() {
                    start = Some(parse_datetime(prop.value.trim(), &prop.params)?);
                }
            }
            "STATUS" => {
                if status.is_none() && !prop.value.trim().is_empty() {
                    status = Some(prop.value.trim().to_string());
                }
            }
            "PERCENT-COMPLETE" => {
                if percent_complete.is_none() {
                    let value = parse_u32_property("PERCENT-COMPLETE", prop.value.trim())?;
                    if value > 100 {
                        return Err(IcalError::InvalidValue(format!(
                            "PERCENT-COMPLETE: {}",
                            prop.value.trim()
                        )));
                    }
                    percent_complete = Some(value as u8);
                }
            }
            "COMPLETED" => {
                if completed.is_none() {
                    completed = Some(parse_utc_value(prop.value.trim())?);
                }
            }
            "PRIORITY" => {
                if priority.is_none() {
                    let value = parse_u32_property("PRIORITY", prop.value.trim())?;
                    if value > 9 {
                        return Err(IcalError::InvalidValue(format!(
                            "PRIORITY: {}",
                            prop.value.trim()
                        )));
                    }
                    priority = Some(value as u8);
                }
            }
            "RRULE" => {
                if rrule.is_none() && !prop.value.trim().is_empty() {
                    rrule = Some(prop.value.trim().to_string());
                }
            }
            _ => custom.push(custom_property(prop)),
        }
    }

    // A VALARM inside a VTODO is ignored (Todo has no alarms field in 0.1).
    Ok(Todo {
        uid,
        summary,
        description,
        due,
        start,
        status,
        percent_complete,
        completed,
        priority,
        rrule,
        custom,
    })
}

fn build_alarm(comp: RawComponent) -> Result<Alarm, IcalError> {
    let mut action = None;
    let mut trigger = None;
    let mut description = None;
    let mut summary = None;

    for prop in comp.props {
        match prop.name.as_str() {
            "ACTION" => {
                if action.is_none() && !prop.value.trim().is_empty() {
                    action = Some(prop.value.trim().to_ascii_uppercase());
                }
            }
            "TRIGGER" => {
                if trigger.is_none() {
                    trigger = Some(parse_trigger(prop.value.trim(), &prop.params)?);
                }
            }
            "DESCRIPTION" => {
                if description.is_none() {
                    description = Some(unescape_text(&prop.value));
                }
            }
            "SUMMARY" if summary.is_none() => {
                summary = Some(unescape_text(&prop.value));
            }
            _ => {}
        }
    }

    let action =
        action.ok_or_else(|| IcalError::MalformedLine("VALARM is missing ACTION".to_string()))?;
    let trigger =
        trigger.ok_or_else(|| IcalError::MalformedLine("VALARM is missing TRIGGER".to_string()))?;
    Ok(Alarm {
        action,
        trigger,
        description,
        summary,
    })
}

fn parse_trigger(raw: &str, params: &[(String, String)]) -> Result<Trigger, IcalError> {
    if raw.is_empty() {
        return Err(IcalError::InvalidDateTime(raw.to_string()));
    }
    let value_type = param(params, "VALUE").map(str::to_ascii_uppercase);
    let first = raw.chars().next().unwrap_or(' ');
    if matches!(value_type.as_deref(), Some("DATE-TIME") | Some("DATE")) || first.is_ascii_digit() {
        Ok(Trigger::Absolute(parse_datetime(raw, params)?))
    } else if first == 'P' || first == '+' || first == '-' {
        Ok(Trigger::Relative(raw.to_string()))
    } else {
        Err(IcalError::InvalidDateTime(raw.to_string()))
    }
}

fn parse_u32_property(name: &str, raw: &str) -> Result<u32, IcalError> {
    raw.parse::<u32>()
        .map_err(|_| IcalError::InvalidValue(format!("{name}: {raw}")))
}

fn parse_utc_value(raw: &str) -> Result<DateTime<Utc>, IcalError> {
    let core = raw
        .strip_suffix('Z')
        .ok_or_else(|| IcalError::InvalidDateTime(raw.to_string()))?;
    let local = NaiveDateTime::parse_from_str(core, "%Y%m%dT%H%M%S")
        .map_err(|_| IcalError::InvalidDateTime(raw.to_string()))?;
    Ok(Utc.from_utc_datetime(&local))
}

fn parse_datetime(raw: &str, params: &[(String, String)]) -> Result<DateTimeSpec, IcalError> {
    let invalid = || IcalError::InvalidDateTime(raw.to_string());
    let value = raw.trim().to_ascii_uppercase();
    if value.is_empty() {
        return Err(invalid());
    }
    let value_type = param(params, "VALUE").map(str::to_ascii_uppercase);
    let tzid = param(params, "TZID").map(std::string::ToString::to_string);

    let all_digits = value.chars().all(|ch| ch.is_ascii_digit());
    if value_type.as_deref() == Some("DATE") || (value.len() == 8 && all_digits) {
        if value.len() != 8 || !all_digits {
            return Err(invalid());
        }
        let date = NaiveDate::parse_from_str(&value, "%Y%m%d").map_err(|_| invalid())?;
        return Ok(DateTimeSpec::Date(date));
    }

    if let Some(kind) = value_type.as_deref() {
        if kind != "DATE-TIME" {
            return Err(invalid());
        }
    }

    let (core, is_utc) = match value.strip_suffix('Z') {
        Some(core) => (core, true),
        None => (value.as_str(), false),
    };
    let local = NaiveDateTime::parse_from_str(core, "%Y%m%dT%H%M%S").map_err(|_| invalid())?;

    match (is_utc, tzid) {
        (true, Some(_)) => Err(invalid()),
        (true, None) => Ok(DateTimeSpec::Utc(Utc.from_utc_datetime(&local))),
        (false, Some(tzid)) => {
            if tzid.is_empty() {
                Err(invalid())
            } else {
                Ok(DateTimeSpec::Zoned { local, tzid })
            }
        }
        (false, None) => Ok(DateTimeSpec::Floating(local)),
    }
}
