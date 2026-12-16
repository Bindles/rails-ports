use wizard::{Wizard, WizardError};

#[test]
fn construction_validates_steps() {
    assert_eq!(Wizard::new::<&str>(&[]), Err(WizardError::EmptySteps));
    assert_eq!(Wizard::new(&["a", "  "]), Err(WizardError::EmptyStep));
    assert_eq!(
        Wizard::new(&["a", " a "]),
        Err(WizardError::DuplicateStep("a".into()))
    );
    let wizard = Wizard::new(&[" address ", "payment", "review"]).unwrap();
    assert_eq!(wizard.steps(), &["address", "payment", "review"]);
    assert_eq!(wizard.current(), "address");
    assert_eq!(wizard.position(), (1, 3));
    assert_eq!(wizard.len(), 3);
    assert!(!wizard.is_empty());
}

#[test]
fn next_and_previous_walk_in_order() {
    let mut wizard = Wizard::new(&["a", "b", "c"]).unwrap();
    assert!(wizard.is_first());
    assert!(!wizard.is_last());
    assert_eq!(wizard.previous_step(), None);
    assert_eq!(wizard.next_step(), Some("b"));
    assert_eq!(wizard.previous(), Err(WizardError::AtFirstStep));

    assert_eq!(wizard.next(), Ok("b"));
    assert_eq!(wizard.current_index(), 1);
    assert_eq!(wizard.previous_step(), Some("a"));
    assert_eq!(wizard.next_step(), Some("c"));
    assert_eq!(wizard.next(), Ok("c"));
    assert!(wizard.is_last());
    assert_eq!(wizard.next(), Err(WizardError::AtLastStep));
    assert_eq!(wizard.previous(), Ok("b"));
    assert_eq!(wizard.current(), "b");
}

#[test]
fn go_to_jumps_and_tracks_first_visits() {
    let mut wizard = Wizard::new(&["a", "b", "c", "d"]).unwrap();
    assert_eq!(wizard.go_to(" c "), Ok("c"));
    assert_eq!(wizard.visited(), vec!["a", "c"]);
    assert_eq!(wizard.go_to("c"), Ok("c"));
    assert_eq!(wizard.visited(), vec!["a", "c"]);
    assert_eq!(wizard.go_to("b"), Ok("b"));
    assert_eq!(wizard.go_to("a"), Ok("a"));
    assert_eq!(wizard.visited(), vec!["a", "c", "b"]);
    assert_eq!(
        wizard.go_to("missing"),
        Err(WizardError::UnknownStep("missing".into()))
    );
    assert_eq!(wizard.step_index("d"), Some(3));
    assert_eq!(wizard.step_index("missing"), None);
}

#[test]
fn previous_after_jump_records_skipped_step_once() {
    let mut wizard = Wizard::new(&["a", "b", "c", "d"]).unwrap();
    wizard.go_to("d").unwrap();
    assert_eq!(wizard.visited(), vec!["a", "d"]);
    assert_eq!(wizard.previous(), Ok("c"));
    assert_eq!(wizard.visited(), vec!["a", "d", "c"]);
    assert_eq!(wizard.previous(), Ok("b"));
    assert_eq!(wizard.visited(), vec!["a", "d", "c", "b"]);
    assert_eq!(wizard.next(), Ok("c"));
    assert_eq!(wizard.visited(), vec!["a", "d", "c", "b"]);
}

#[test]
fn finish_only_works_on_last_step_and_blocks_navigation() {
    let mut wizard = Wizard::new(&["a", "b"]).unwrap();
    assert_eq!(wizard.finish(), Err(WizardError::NotAtLastStep));
    assert!(!wizard.is_finished());
    wizard.next().unwrap();
    assert_eq!(wizard.finish(), Ok(()));
    assert!(wizard.is_finished());
    assert_eq!(wizard.finish(), Err(WizardError::AlreadyFinished));
    assert_eq!(wizard.next(), Err(WizardError::AlreadyFinished));
    assert_eq!(wizard.previous(), Err(WizardError::AlreadyFinished));
    assert_eq!(wizard.go_to("a"), Err(WizardError::AlreadyFinished));
}

#[test]
fn restart_clears_history_and_finished_state() {
    let mut wizard = Wizard::new(&["a", "b", "c"]).unwrap();
    wizard.go_to("c").unwrap();
    wizard.finish().unwrap();
    wizard.restart();
    assert_eq!(wizard.current(), "a");
    assert_eq!(wizard.current_index(), 0);
    assert!(!wizard.is_finished());
    assert_eq!(wizard.visited(), vec!["a"]);
    assert!(!wizard.is_last());
}

#[test]
fn single_step_wizard_can_finish_immediately() {
    let mut wizard = Wizard::new(&["only"]).unwrap();
    assert!(wizard.is_first());
    assert!(wizard.is_last());
    assert_eq!(wizard.next(), Err(WizardError::AtLastStep));
    assert_eq!(wizard.previous(), Err(WizardError::AtFirstStep));
    assert_eq!(wizard.finish(), Ok(()));
    assert!(wizard.is_finished());
}

#[test]
fn trimmed_lookup_and_unknown_jump_leave_state_unchanged() {
    let mut wizard = Wizard::new(&["start", "details", "confirm"]).unwrap();
    assert_eq!(wizard.step_index(" details "), Some(1));
    assert_eq!(wizard.step_index(""), None);
    assert_eq!(
        wizard.go_to("missing"),
        Err(WizardError::UnknownStep("missing".into()))
    );
    assert_eq!(wizard.current(), "start");
    assert_eq!(wizard.visited(), vec!["start"]);
}

#[test]
fn restart_after_partial_navigation_resets_visits() {
    let mut wizard = Wizard::new(&["a", "b", "c"]).unwrap();
    wizard.next().unwrap();
    wizard.go_to("c").unwrap();
    assert_eq!(wizard.visited(), vec!["a", "b", "c"]);
    wizard.restart();
    assert_eq!(wizard.current(), "a");
    assert_eq!(wizard.position(), (1, 3));
    assert_eq!(wizard.visited(), vec!["a"]);
    wizard.next().unwrap();
    assert_eq!(wizard.visited(), vec!["a", "b"]);
}

#[test]
fn error_display_messages_are_stable() {
    let cases = [
        (WizardError::EmptySteps, "a wizard needs at least one step"),
        (WizardError::EmptyStep, "step names must not be empty"),
        (WizardError::DuplicateStep("a".into()), "duplicate step `a`"),
        (WizardError::UnknownStep("x".into()), "unknown step `x`"),
        (WizardError::AtFirstStep, "already at the first step"),
        (WizardError::AtLastStep, "already at the last step"),
        (
            WizardError::NotAtLastStep,
            "can only finish from the last step",
        ),
        (
            WizardError::AlreadyFinished,
            "the wizard is already finished",
        ),
    ];
    for (error, expected) in cases {
        assert_eq!(error.to_string(), expected);
    }
    fn assert_error<E: std::error::Error + Send + Sync + 'static>() {}
    assert_error::<WizardError>();
}
