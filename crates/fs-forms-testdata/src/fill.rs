//! The value channels of one generated record, and what a wish for a detail page (`full`, `fields`) adds to them.
//!
//! Pattern: Builder step (pure; the strategies are the `ValueMaker`s of the builder) + Specification (`many`: what the
//! declaration of the form says, no form or program is named).

use fs_interfaces::forms::{Art, Channel, Form, MARK_CHANNEL};
use rand::rngs::ChaCha8Rng;

use crate::content::ContentCtx;
use crate::error::{Failure, SampleCode, fail};
use crate::spec::{SetWish, Span};
use crate::value::{Flavor, MakeCx, Record, Value, ValueMaker};

/// A channel that takes many fields (`fields` 0..n): the fields come with their own names, see `SetWish::fields`.
pub(crate) fn many(channel: &Channel) -> bool {
    channel.count.max.is_none_or(|m| m > 1) && channel.arts.contains(&Art::Text)
}

/// A channel no generator fills: `mark` is the KEY of a kind of actor that only the owner of the account knows (`MarkKey`); a made-up
/// word is no key, and a made-up key would call a person an AI.
pub(crate) fn never_made(name: &str) -> bool {
    name == MARK_CHANNEL
}

/// The channel `media-type` is the media type of `content` (AS2 `mediaType`, RFC 6838): a made-up word is no media type, so it gets a real
/// one. Departure: the channel NAME of the catalog is known here (the art `text` says nothing about it); card: let the catalog carry it.
fn media_type(channel: &Channel) -> Option<Value> {
    (channel.name == "media-type").then(|| Value::Text("text/markdown".to_owned()))
}

/// The wish `fields` against the form, once per set: it needs exactly ONE many-valued channel, names that are not empty, not twice and
/// not a channel of the form.
///
/// # Errors
/// `case-impossible` for each of those.
pub(crate) fn check(wish: &SetWish, form: &Form) -> Result<(), Failure> {
    if wish.fields.is_empty() {
        return Ok(());
    }
    let bad = |what: String| Err(fail(SampleCode::CaseImpossible, "what", what));
    if form.channels.iter().filter(|c| many(c)).count() != 1 {
        return bad(format!(
            "fields need exactly one many-valued channel in {}",
            form.key()
        ));
    }
    for (at, name) in wish.fields.iter().enumerate() {
        if name.trim().is_empty() || wish.fields[..at].contains(name) {
            return bad(format!("field name empty or twice: {name:?}"));
        }
        if form.channel(name).is_some() {
            return bad(format!("the field name {name} is a channel of the form"));
        }
    }
    Ok(())
}

/// What one record is made against.
pub(crate) struct Make<'a> {
    pub(crate) makers: &'a [Box<dyn ValueMaker>],
    pub(crate) form: &'a Form,
    pub(crate) ctx: &'a ContentCtx,
    pub(crate) parent: Option<&'a str>,
    pub(crate) span: Span,
    pub(crate) n: usize,
    pub(crate) flavor: Flavor,
    pub(crate) pools: &'a [(String, Vec<String>)],
    pub(crate) earlier: &'a [String],
    /// `SetWish::full`.
    pub(crate) full: bool,
}

/// The values of every value channel of the form (the channels of the `Order` relation and the parent are made by the caller).
///
/// # Errors
/// `unsupported` for an art without a strategy; `case-impossible` when a declared field name is also a channel of the form.
pub(crate) fn channels(
    make: &Make<'_>,
    rng: &mut ChaCha8Rng,
    record: &mut Record,
) -> Result<(), Failure> {
    let Make { form, ctx, n, .. } = *make;
    let whole = make.full;
    let skip = |name: &str| {
        ctx.order
            .as_ref()
            .is_some_and(|o| o.from == name || o.to == name || o.all_day.as_deref() == Some(name))
            || make.parent == Some(name)
            || never_made(name)
    };
    for channel in form.channels.iter().filter(|c| !skip(&c.name)) {
        let Some(&art) = channel.arts.first() else {
            continue;
        };
        if matches!(art, Art::Records | Art::Command) {
            continue;
        }
        let pool = make
            .pools
            .iter()
            .find(|(c, _)| *c == channel.name)
            .map_or(&[][..], |(_, p)| p.as_slice());
        if !(channel.required || whole || !pool.is_empty() || n % 2 == 1) {
            continue;
        }
        let names: &[String] = if many(channel) { &ctx.fields } else { &[] };
        // A many-valued channel with declared fields (`check`): one value per field, on the path of the field name.
        let keys: Vec<&str> = if names.is_empty() {
            vec![channel.name.as_str()]
        } else {
            names.iter().map(String::as_str).collect()
        };
        for key in keys {
            let maker = make.makers.iter().find(|m| m.art() == art).ok_or_else(|| {
                fail(
                    SampleCode::Unsupported,
                    "what",
                    format!("no strategy for the art {}", art.name()),
                )
            })?;
            let mut cx = MakeCx {
                rng: &mut *rng,
                index: u32::try_from(n).unwrap_or(u32::MAX),
                span: make.span,
                pool,
                earlier: &make.earlier[..n.min(make.earlier.len())],
                flavor: make.flavor,
            };
            if let Some(value) = media_type(channel).or_else(|| maker.make(&mut cx, channel)) {
                record.insert(key.to_owned(), value);
            }
        }
    }
    Ok(())
}
