//! `delegate_gestures!`: the list of the methods a wrapper of [`crate::Records`] forwards.
//!
//! Pattern: Delegation (see the macro).

/// The gesture side of [`crate::Records`] forwarded to an inner `Records`: a host that WRAPS records (the starter holds them with a session)
/// writes `delegate_gestures!(me => me.records);` inside its `impl Records for ..` and gets every method a gesture, a menu or a create
/// needs. A method left to its default answers "locked" or "no channel" -- the board then says "No action is bound to this gesture
/// here" and the empty state shows no "New" button, with nothing wrong in the description (found in the starter: `HeldRecords` forwarded
/// `command_of` and `can_channel` but not `channel_of`, `can_command`, `invoke_command`).
///
/// `me` names the wrapper in the expression of the inner records.
///
/// Pattern: Delegation (Decorator without a change: the wrapper forwards, the inner records answer); one macro so that the list of
/// forwarded methods stands once. Deviation: a method added to the trait must be added here by hand (the trait keeps its defaults).
#[macro_export]
macro_rules! delegate_gestures {
    ($me:ident => $inner:expr) => {
        fn command_of(&self, at: $crate::FormAt<'_>, channel: &str) -> Option<String> {
            let $me = self;
            $inner.command_of(at, channel)
        }
        fn channel_of(&self, at: $crate::FormAt<'_>, command: &str) -> Option<String> {
            let $me = self;
            $inner.channel_of(at, command)
        }
        fn can_channel(&self, at: $crate::FormAt<'_>, channel: &str, record: Option<&str>) -> bool {
            let $me = self;
            $inner.can_channel(at, channel, record)
        }
        fn invoke(
            &self,
            at: $crate::FormAt<'_>,
            channel: &str,
            record: Option<&str>,
            values: &[(String, String)],
        ) -> $crate::Answer {
            let $me = self;
            $inner.invoke(at, channel, record, values)
        }
        fn invoke_made(
            &self,
            at: $crate::FormAt<'_>,
            channel: &str,
            record: Option<&str>,
            values: &[(String, String)],
        ) -> ($crate::Answer, Option<String>) {
            let $me = self;
            $inner.invoke_made(at, channel, record, values)
        }
        fn can_command(&self, at: $crate::FormAt<'_>, command: &str, record: Option<&str>) -> bool {
            let $me = self;
            $inner.can_command(at, command, record)
        }
        fn invoke_command(
            &self,
            at: $crate::FormAt<'_>,
            command: &str,
            record: Option<&str>,
            args: &[(String, String)],
        ) -> $crate::Answer {
            let $me = self;
            $inner.invoke_command(at, command, record, args)
        }
        fn invoke_command_made(
            &self,
            at: $crate::FormAt<'_>,
            command: &str,
            record: Option<&str>,
            args: &[(String, String)],
        ) -> ($crate::Answer, Option<String>) {
            let $me = self;
            $inner.invoke_command_made(at, command, record, args)
        }
        fn invoke_command_expecting(
            &self,
            at: $crate::FormAt<'_>,
            command: &str,
            record: Option<&str>,
            args: &[(String, String)],
            expect: Option<&$crate::RevisionToken>,
        ) -> ($crate::Answer, Option<String>) {
            let $me = self;
            $inner.invoke_command_expecting(at, command, record, args, expect)
        }
        fn revision(&self, at: $crate::FormAt<'_>, record: &str) -> Option<$crate::RevisionToken> {
            let $me = self;
            $inner.revision(at, record)
        }
        fn naming_field(&self, at: $crate::FormAt<'_>) -> Option<String> {
            let $me = self;
            $inner.naming_field(at)
        }
        fn can_revert(&self, source: $crate::SourceId, command: &str) -> bool {
            let $me = self;
            $inner.can_revert(source, command)
        }
        fn command_decl(
            &self,
            source: $crate::SourceId,
            command: &str,
        ) -> Option<$crate::DeclaredCommand> {
            let $me = self;
            $inner.command_decl(source, command)
        }
        fn command_params(&self, source: $crate::SourceId, command: &str) -> Vec<$crate::Param> {
            let $me = self;
            $inner.command_params(source, command)
        }
        fn asked(
            &self,
            at: $crate::FormAt<'_>,
            record: Option<&str>,
            ask: $crate::CommandAsk,
        ) -> Result<$crate::CommandAsk, $crate::WriteRefused> {
            let $me = self;
            $inner.asked(at, record, ask)
        }
        fn prefill(&self, at: $crate::FormAt<'_>, record: &str, field: &str) -> Vec<String> {
            let $me = self;
            $inner.prefill(at, record, field)
        }
        fn dialogs(&self, at: $crate::FormAt<'_>) -> Option<$crate::OpenDialogs> {
            let $me = self;
            $inner.dialogs(at)
        }
        fn rescope(&self, scope: &str, chosen: Option<&str>) -> bool {
            let $me = self;
            $inner.rescope(scope, chosen)
        }
        fn page(
            &self,
            at: $crate::FormAt<'_>,
            scope: &str,
        ) -> Result<Option<Vec<$crate::FormRow>>, $crate::Coded> {
            let $me = self;
            $inner.page(at, scope)
        }
        fn names_port(&self) -> std::sync::Arc<dyn $crate::Names> {
            let $me = self;
            $inner.names_port()
        }
    };
}
