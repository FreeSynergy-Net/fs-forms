# Date fixture

`de/names.blob`: the German calendar names table (ICU4X blob) of the test data of fs-components, copied unchanged from
`crates/fs-components-mf2/tests/data/packed/dates/de/names.blob` at fs-components rev 1e20720cf1967e0c52602019fe00af000290c2f4.

Licence: the data are CLDR data, under the Unicode License v3 (Unicode-3.0).

Rule: copy it again at every pin of `fs-components-mf2` / fs-components (the blob format follows the ICU4X version there). A blob
of the wrong version is not an error in the host: the names turn neutral, and `tests/dates_inject.rs` goes red. Check the copy with
`cmp` against the checkout of the pinned rev (`~/.cargo/git/checkouts/fs-components-*/<rev>/crates/fs-components-mf2/tests/data/packed/dates/de/names.blob`).
