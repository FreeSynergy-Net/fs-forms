//! Three kinds of log line: [`line`] for a command the host sent (Host -> service) and what the service answered (-> answer), written by
//! `FormRecords::commit`; [`unsent`] for a gesture the host stopped before the module was asked (`host -> not sent -> refused`),
//! written by `WriteGate::gesture`; [`reload_failed`] for a reading that failed after an accepted call. All go out through [`say`]. The line of a sent command names the provider, the form, the command key, the record and the argument keys (never the values), and the answer: `accepted`,
//! or `refused <code>`. It holds no program name and no field name of its own; everything in it comes from the call.
//!
//! Pattern: Decorator (a call and its answer become one text line) – deviation: nothing wrapped, a pure formatter.

use super::Invocation;
use crate::view::Coded;

/// The line for one call and its answer. `provider` is the one the service names (`planning`, `fake`); empty = `unknown`.
#[must_use]
pub fn line(provider: &str, call: &Invocation, answer: &Result<(), Coded>) -> String {
    let who = if provider.is_empty() {
        "unknown"
    } else {
        provider
    };
    let record = call.record.as_deref().unwrap_or("-");
    let args: Vec<&str> = call.args.iter().map(|(k, _)| k.as_str()).collect();
    let answer = match answer {
        Ok(()) => "accepted".to_owned(),
        Err(c) => format!("refused {}", c.code),
    };
    format!(
        "command {} form={} record={record} args=[{}]: host -> {who} -> {answer}",
        call.command,
        call.form,
        args.join(",")
    )
}

/// The line for a reading that failed after an accepted call: the code and the `module`, `cause` and `status` parameters of the
/// failure and what stays. Other parameters (e.g. `reason`, which can hold text of the user) are left out, like the argument values of [`line`].
#[must_use]
pub fn reload_failed(why: &Coded) -> String {
    let params: Vec<String> = why
        .params
        .iter()
        .filter(|(k, _)| matches!(k.as_str(), "module" | "cause" | "status"))
        .map(|(k, v)| format!("{k}={v}"))
        .collect();
    format!(
        "reload failed: {}{}: kept the forms of the last read",
        why.code,
        if params.is_empty() {
            String::new()
        } else {
            format!(" [{}]", params.join(","))
        }
    )
}

#[cfg(test)]
thread_local! {
    /// The lines of this thread (a test reads what the host said; the tests of the crate run one per thread).
    pub static SAID: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Say one line of the host on the log (stderr); in a test it is kept for the thread too.
pub fn say(line: &str) {
    eprintln!("fs-forms-run: {line}");
    #[cfg(test)]
    SAID.with(|s| s.borrow_mut().push(line.to_owned()));
}

/// The line for a gesture that stopped before the module was asked (nothing was sent): the place, the trigger, the commands the
/// place binds, the code and its parameters, and `refused`, so a log search for `refused` finds it next to the refusals of the module.
#[must_use]
pub fn unsent(
    place: &str,
    trigger: &str,
    commands: &[&str],
    refused: &fs_components_core::form_write::WriteRefused,
) -> String {
    let params: Vec<String> = refused
        .params
        .iter()
        .map(|(k, v)| format!("{k}={v}"))
        .collect();
    format!(
        "command {} place={place} trigger={trigger}: host -> not sent -> refused {}{}",
        if commands.is_empty() {
            "-".to_owned()
        } else {
            commands.join(",")
        },
        refused.code,
        if params.is_empty() {
            String::new()
        } else {
            format!(" [{}]", params.join(","))
        }
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SourceId;

    fn call() -> Invocation {
        Invocation {
            source: SourceId::UNSAID,
            form: "cards-in-columns".into(),
            command: "card.move".into(),
            record: Some("a".into()),
            args: vec![("column".into(), "doing".into())],
            expect: None,
        }
    }

    #[test]
    fn an_accepted_call_names_host_service_and_answer() {
        let l = line("planning", &call(), &Ok(()));
        assert_eq!(
            l,
            "command card.move form=cards-in-columns record=a args=[column]: host -> planning -> accepted"
        );
    }

    #[test]
    fn a_gesture_stopped_before_the_module_says_so_and_names_the_command() {
        let mut why = fs_components_core::form_write::WriteRefused::new("form-write-missing");
        why.params.push(("field".to_owned(), "name".to_owned()));
        let l = unsent("block:board/boards", "create", &["board.create"], &why);
        assert_eq!(
            l,
            "command board.create place=block:board/boards trigger=create: host -> not sent -> refused form-write-missing [field=name]"
        );
    }

    #[test]
    fn a_refusal_carries_its_code() {
        let l = line("", &call(), &Err(Coded::new("host-notice-invoke-refused")));
        assert!(l.ends_with("host -> unknown -> refused host-notice-invoke-refused"));
    }

    #[test]
    fn a_failed_reading_logs_module_cause_status_but_not_the_reason() {
        let mut why = Coded::new("host-notice-data-unreachable");
        why.params.push(("module".into(), "planning".into()));
        why.params
            .push(("reason".into(), "no board \"work\"".into()));
        let l = reload_failed(&why);
        assert!(l.contains("module=planning"), "{l}");
        assert!(!l.contains("work") && !l.contains("reason"), "{l}");
    }
}
