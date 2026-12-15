use chrono::{DateTime, Utc};

use crate::text::{escape_text, fold_line, format_property, quote_param, sanitize_single_line};
use crate::{Alarm, Calendar, DateTimeSpec, Event, Todo, Trigger};

pub(crate) fn write_calendar(calendar: &Calendar) -> String {
    let mut lines: Vec<String> = Vec::new();
    lines.push("BEGIN:VCALENDAR".to_string());
    lines.push(format!(
        "VERSION:{}",
        sanitize_single_line(calendar.version.trim())
    ));
    lines.push(format!("PRODID:{}", escape_text(&calendar.prodid)));
    if let Some(calscale) = &calendar.calscale {
        if !calscale.trim().is_empty() {
            lines.push(format!(
                "CALSCALE:{}",
                sanitize_single_line(calscale.trim())
            ));
        }
    }
    if let Some(method) = &calendar.method {
        if !method.trim().is_empty() {
            lines.push(format!("METHOD:{}", sanitize_single_line(method.trim())));
        }
    }

    for event in &calendar.events {
        write_event(&mut lines, event);
    }
    for todo in &calendar.todos {
        write_todo(&mut lines, todo);
    }
    for prop in &calendar.custom {
        lines.push(format_property(&prop.name, &prop.params, &prop.value));
    }
    lines.push("END:VCALENDAR".to_string());

    let mut out = String::new();
    for line in lines {
        out.push_str(&fold_line(&line));
        out.push_str("\r\n");
    }
    out
}

fn utc_text(dt: &DateTime<Utc>) -> String {
    dt.format("%Y%m%dT%H%M%SZ").to_string()
}

fn push_datetime(lines: &mut Vec<String>, name: &str, spec: &DateTimeSpec) {
    match spec {
        DateTimeSpec::Utc(dt) => lines.push(format!("{name}:{}", utc_text(dt))),
        DateTimeSpec::Floating(local) => {
            lines.push(format!("{name}:{}", local.format("%Y%m%dT%H%M%S")))
        }
        DateTimeSpec::Date(date) => {
            lines.push(format!("{name};VALUE=DATE:{}", date.format("%Y%m%d")))
        }
        DateTimeSpec::Zoned { local, tzid } => lines.push(format!(
            "{name};TZID={}:{}",
            quote_param(tzid),
            local.format("%Y%m%dT%H%M%S")
        )),
    }
}

#[derive(PartialEq, Eq)]
enum ExKey {
    Utc,
    Floating,
    Date,
    Zoned(String),
}

fn write_exdates(lines: &mut Vec<String>, exdates: &[DateTimeSpec]) {
    if exdates.is_empty() {
        return;
    }
    let mut groups: Vec<(ExKey, Vec<String>)> = Vec::new();
    for spec in exdates {
        let (key, value) = match spec {
            DateTimeSpec::Utc(dt) => (ExKey::Utc, utc_text(dt)),
            DateTimeSpec::Floating(local) => {
                (ExKey::Floating, local.format("%Y%m%dT%H%M%S").to_string())
            }
            DateTimeSpec::Date(date) => (ExKey::Date, date.format("%Y%m%d").to_string()),
            DateTimeSpec::Zoned { local, tzid } => (
                ExKey::Zoned(tzid.clone()),
                local.format("%Y%m%dT%H%M%S").to_string(),
            ),
        };
        if let Some((_, values)) = groups.iter_mut().find(|(k, _)| *k == key) {
            values.push(value);
        } else {
            groups.push((key, vec![value]));
        }
    }
    for (key, values) in groups {
        let mut line = String::from("EXDATE");
        match key {
            ExKey::Date => line.push_str(";VALUE=DATE"),
            ExKey::Zoned(tzid) => {
                line.push_str(";TZID=");
                line.push_str(&quote_param(&tzid));
            }
            ExKey::Utc | ExKey::Floating => {}
        }
        line.push(':');
        line.push_str(&values.join(","));
        lines.push(line);
    }
}

fn write_event(lines: &mut Vec<String>, event: &Event) {
    lines.push("BEGIN:VEVENT".to_string());
    if let Some(uid) = &event.uid {
        lines.push(format!("UID:{}", escape_text(uid)));
    }
    if let Some(dtstamp) = &event.dtstamp {
        lines.push(format!("DTSTAMP:{}", utc_text(dtstamp)));
    }
    push_datetime(lines, "DTSTART", &event.start);
    if let Some(end) = &event.end {
        push_datetime(lines, "DTEND", end);
    }
    if let Some(duration) = &event.duration {
        lines.push(format!(
            "DURATION:{}",
            sanitize_single_line(duration.trim())
        ));
    }
    if let Some(summary) = &event.summary {
        lines.push(format!("SUMMARY:{}", escape_text(summary)));
    }
    if let Some(description) = &event.description {
        lines.push(format!("DESCRIPTION:{}", escape_text(description)));
    }
    if let Some(location) = &event.location {
        lines.push(format!("LOCATION:{}", escape_text(location)));
    }
    if let Some(rrule) = &event.rrule {
        lines.push(format!("RRULE:{}", sanitize_single_line(rrule.trim())));
    }
    write_exdates(lines, &event.exdates);
    if !event.categories.is_empty() {
        let joined = event
            .categories
            .iter()
            .map(|category| escape_text(category))
            .collect::<Vec<_>>()
            .join(",");
        lines.push(format!("CATEGORIES:{joined}"));
    }
    if let Some(url) = &event.url {
        lines.push(format!("URL:{}", sanitize_single_line(url.trim())));
    }
    if let Some(status) = &event.status {
        lines.push(format!("STATUS:{}", sanitize_single_line(status.trim())));
    }
    if let Some(sequence) = event.sequence {
        lines.push(format!("SEQUENCE:{sequence}"));
    }
    if let Some(created) = &event.created {
        lines.push(format!("CREATED:{}", utc_text(created)));
    }
    if let Some(last_modified) = &event.last_modified {
        lines.push(format!("LAST-MODIFIED:{}", utc_text(last_modified)));
    }
    for prop in &event.custom {
        lines.push(format_property(&prop.name, &prop.params, &prop.value));
    }
    for alarm in &event.alarms {
        write_alarm(lines, alarm);
    }
    lines.push("END:VEVENT".to_string());
}

fn write_todo(lines: &mut Vec<String>, todo: &Todo) {
    lines.push("BEGIN:VTODO".to_string());
    if let Some(uid) = &todo.uid {
        lines.push(format!("UID:{}", escape_text(uid)));
    }
    if let Some(start) = &todo.start {
        push_datetime(lines, "DTSTART", start);
    }
    if let Some(due) = &todo.due {
        push_datetime(lines, "DUE", due);
    }
    if let Some(summary) = &todo.summary {
        lines.push(format!("SUMMARY:{}", escape_text(summary)));
    }
    if let Some(description) = &todo.description {
        lines.push(format!("DESCRIPTION:{}", escape_text(description)));
    }
    if let Some(status) = &todo.status {
        lines.push(format!("STATUS:{}", sanitize_single_line(status.trim())));
    }
    if let Some(percent) = todo.percent_complete {
        lines.push(format!("PERCENT-COMPLETE:{percent}"));
    }
    if let Some(completed) = &todo.completed {
        lines.push(format!("COMPLETED:{}", utc_text(completed)));
    }
    if let Some(priority) = todo.priority {
        lines.push(format!("PRIORITY:{priority}"));
    }
    if let Some(rrule) = &todo.rrule {
        lines.push(format!("RRULE:{}", sanitize_single_line(rrule.trim())));
    }
    for prop in &todo.custom {
        lines.push(format_property(&prop.name, &prop.params, &prop.value));
    }
    lines.push("END:VTODO".to_string());
}

fn write_alarm(lines: &mut Vec<String>, alarm: &Alarm) {
    lines.push("BEGIN:VALARM".to_string());
    lines.push(format!(
        "ACTION:{}",
        sanitize_single_line(alarm.action.trim())
    ));
    match &alarm.trigger {
        Trigger::Relative(value) => {
            lines.push(format!("TRIGGER:{}", sanitize_single_line(value.trim())))
        }
        Trigger::Absolute(spec) => push_datetime(lines, "TRIGGER", spec),
    }
    if let Some(description) = &alarm.description {
        lines.push(format!("DESCRIPTION:{}", escape_text(description)));
    }
    if let Some(summary) = &alarm.summary {
        lines.push(format!("SUMMARY:{}", escape_text(summary)));
    }
    lines.push("END:VALARM".to_string());
}
