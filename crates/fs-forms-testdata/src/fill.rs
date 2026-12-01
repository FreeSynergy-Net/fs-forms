//! The value channels of one generated record, and what a form of ONE whole record (a detail page) adds to them.
//!
//! Pattern: Builder step (pure; the strategies are the `ValueMaker`s of the builder) + Specification (`whole`, `many`: what the
//! declaration of the form says, no form or program is named).

use fs_interfaces::forms::{Art, Channel, Form};
use rand::rngs::ChaCha8Rng;

use crate::content::ContentCtx;
use crate::error::{Failure, SampleCode, fail};
use crate::spec::Span;
use crate::value::{Flavor, MakeCx, Record, ValueMaker};

/// A form that shows ONE record as a whole: its channel of art `records` takes exactly one record (`single-record`: `item | records | 1`).
/// Such a page shows every field it has, so the generator fills every optional channel, not every second record.
pub(crate) fn whole(form: &Form) -> bool {
    form.channels
        .iter()
        .any(|c| c.arts.contains(&Art::Records) && c.count.min == 1 && c.count.max == Some(1))
}

/// A channel that takes many fields (`fields` 0..n): the fields come with their own names, see `SetWish::fields`.
pub(crate) fn many(channel: &Channel) -> bool {
    channel.count.max.is_none_or(|m| m > 1) && channel.arts.contains(&Art::Text)
}

/// Whether a made-up word cannot stand in for the value: the media type of the content must be a media type, so it stays empty.
fn no_word_fits(channel: &Channel) -> bool {
    channel.name == "media-type"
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
    let whole = whole(form);
    let skip = |name: &str| {
        ctx.order
            .as_ref()
            .is_some_and(|o| o.from == name || o.to == name || o.all_day.as_deref() == Some(name))
            || make.parent == Some(name)
    };
    for channel in form.channels.iter().filter(|c| !skip(&c.name)) {
        let Some(&art) = channel.arts.first() else {
            continue;
        };
        if matches!(art, Art::Records | Art::Command) || (whole && no_word_fits(channel)) {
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
        let names: &[String] = if whole && many(channel) {
            &ctx.fields
        } else {
            &[]
        };
        // A many-valued channel with declared fields: one value per field, on the path of the field name.
        for name in names {
            if form.channel(name).is_some() {
                return Err(fail(
                    SampleCode::CaseImpossible,
                    "what",
                    format!("the field name {name} is a channel of the form"),
                ));
            }
        }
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
            if let Some(value) = maker.make(&mut cx, channel) {
                record.insert(key.to_owned(), value);
            }
        }
    }
    Ok(())
}
