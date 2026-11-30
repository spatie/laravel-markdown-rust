# Fixture sources

`basic.md` comes from `spatie/laravel-markdown` 2.8.0, commit `eabe8c7e31c2739ad0fe63ba04eb2e3189608187`, `tests/MarkdownRendererTest.php`. `basic.html` uses its unhighlighted snapshot with the documented `data-lang` attribute added.

`alias.md` and `function.md` come from `spatie/freek.dev` commit `1ef00da4b032f18b1356adc1708cf0d12d4fa0c1`, `tests/Feature/BashHighlightingTest.php`. The repository is MIT licensed, copyright Freek Van der Herten. The package source is MIT licensed, copyright Spatie. See the respective source repositories for their full license notices.

These are source fixtures and independently asserted output contracts, not a claim that the PHP test suite was executed here. No production posts or database contents were used.

The extension, front matter, theme and view cases were adapted from `spatie/laravel-markdown` commit `2e0bab819ed8495f6e569b8f18bc28daba55cc6a`: `MarkdownRendererTest.php`, `MarkdownRendererSettingsTest.php`, `MarkdownInlineParserTest.php`, `MarkdownFrontMatterRendererTest.php`, `MarkdownBladeDirectiveTest.php`, `MarkdownBladeComponentTest.php`, and their stubs. Expectations use native parser, highlighter and view contracts rather than copying dependency-specific HTML or assertions over PHP reflection internals.

Line highlight/focus ranges and addition/deletion markers follow that revision's `docs/advanced-usage/highlighting-lines.md` guide and its linked `spatie/commonmark-shiki-highlighter` syntax. The Rust API makes marker removal opt-in to preserve literal code by default.
