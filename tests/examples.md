# What is reported and what is not

❌ is a violation, ✅ is fine. Without a config above the code, the defaults apply.

The marks and the lines below the code are generated from what `check` reports, and `cargo test` fails when the tool reports anything else.

<!-- INSTA_UPDATE=always cargo test examples writes this list, the marks and the `- Line` lines -->

**Doc comments in PHP**

- ❌ [PHP: a description](#-php-a-description)
- ❌ [PHP: a description above the tags](#-php-a-description-above-the-tags)
- ✅ [PHP: types that the signature cannot say](#-php-types-that-the-signature-cannot-say)
- ✅ [PHP: a few words after a tag](#-php-a-few-words-after-a-tag)
- ❌ [PHP: a few words after a tag that the config keeps bare](#-php-a-few-words-after-a-tag-that-the-config-keeps-bare)
- ✅ [PHP: bare tags, and words after the others](#-php-bare-tags-and-words-after-the-others)
- ✅ [PHP: the text of a tag goes on, indented](#-php-the-text-of-a-tag-goes-on-indented)
- ❌ [PHP: the text of a tag goes on, not indented](#-php-the-text-of-a-tag-goes-on-not-indented)
- ❌ [PHP: a tag outside the list](#-php-a-tag-outside-the-list)
- ✅ [PHP: tags of PHPUnit](#-php-tags-of-phpunit)
- ✅ [PHP: a tag added to the list](#-php-a-tag-added-to-the-list)
- ✅ [PHP: `@inheritDoc`](#-php-inheritdoc)
- ✅ [PHP: tags of Psalm and PHPStan](#-php-tags-of-psalm-and-phpstan)
- ✅ [PHP: code that coverage leaves out](#-php-code-that-coverage-leaves-out)
- ❌ [PHP: a description below `@codeCoverageIgnore`](#-php-a-description-below-codecoverageignore)
- ❌ [PHP: `@var` in a comment with one star](#-php-var-in-a-comment-with-one-star)

**Doc comments in JavaScript and TypeScript**

- ❌ [TypeScript: a description of a function](#-typescript-a-description-of-a-function)
- ❌ [TypeScript: a description of a property](#-typescript-a-description-of-a-property)
- ✅ [TypeScript: tags only](#-typescript-tags-only)
- ❌ [TypeScript: a tag outside the list](#-typescript-a-tag-outside-the-list)
- ❌ [JavaScript: a description](#-javascript-a-description)
- ✅ [JavaScript: types in JSDoc](#-javascript-types-in-jsdoc)

**Doc comments in Rust**

- ❌ [Rust: `///` above an item](#-rust--above-an-item)
- ❌ [Rust: `//!` at the top of a file](#-rust--at-the-top-of-a-file)
- ❌ [Rust: `/** */`](#-rust--)
- ✅ [Rust: doc comments where the rule is off](#-rust-doc-comments-where-the-rule-is-off)
- ✅ [Rust: `//` above a function](#-rust--above-a-function)

**Docstrings in Python**

- ✅ [Python: a docstring](#-python-a-docstring)
- ❌ [Python: a description in `#` lines](#-python-a-description-in--lines)

**Block comments**

- ❌ [`/* */` above code](#---above-code)
- ❌ [`/** */` in a language without docblocks](#---in-a-language-without-docblocks)
- ✅ [`{/* */}` between JSX elements](#---between-jsx-elements)
- ❌ [`/* */` inside a JSX expression](#---inside-a-jsx-expression)

**Comments above code**

- ✅ [Up to two lines](#-up-to-two-lines)
- ❌ [Three lines](#-three-lines)
- ❌ [A header with a blank line below it](#-a-header-with-a-blank-line-below-it)
- ✅ [The same comment right above the code](#-the-same-comment-right-above-the-code)
- ❌ [A license header](#-a-license-header)
- ✅ [A license header that the config allows](#-a-license-header-that-the-config-allows)
- ❌ [A header in a Dockerfile](#-a-header-in-a-dockerfile)

**Comments at the end of a line**

- ✅ [A short note on a string, number or date](#-a-short-note-on-a-string-number-or-date)
- ❌ [A note on anything else](#-a-note-on-anything-else)
- ❌ [A note longer than 60 characters](#-a-note-longer-than-60-characters)
- ✅ [A note that the config allows](#-a-note-that-the-config-allows)
- ✅ [The version of a pinned action](#-the-version-of-a-pinned-action)
- ❌ [Anything else next to an action](#-anything-else-next-to-an-action)
- ✅ [The reason for a permission](#-the-reason-for-a-permission)

**Comments that a tool reads**

- ✅ [A tool directive](#-a-tool-directive)
- ✅ [A tool directive in a Dockerfile](#-a-tool-directive-in-a-dockerfile)
- ❌ [A long reason above a directive](#-a-long-reason-above-a-directive)

**Rules that are off until set**

- ❌ [A comment without the required words](#-a-comment-without-the-required-words)
- ✅ [A comment with the required words](#-a-comment-with-the-required-words)
- ❌ [A comment with forbidden words](#-a-comment-with-forbidden-words)

## Doc comments in PHP

A `/** */` comment may hold tags, not descriptions. The tags in the list of `docblock` are allowed: `@param`, `@return`, `@var`, `@throws`, `@template`, `@deprecated`, `@phpstan-*` and others.

### ❌ PHP: a description

```php
<?php

/** Formats prices. */
final class Price {}
```

- Line 3: docblocks may hold tags only, not descriptions (`docblock`)

### ❌ PHP: a description above the tags

One line of prose is enough, also when the rest is tags.

```php
<?php

/**
 * Formats a price.
 *
 * @param int $cents
 */
function format(int $cents): string {}
```

- Line 3: docblocks may hold tags only, not descriptions (`docblock`)

### ✅ PHP: types that the signature cannot say

```php
<?php

/**
 * @param array{
 *     currency: string,
 *     cents: int,
 * } $row
 * @return list<string>
 * @throws PriceException
 */
function format(array $row): array {}
```

### ✅ PHP: a few words after a tag

The text on the line of an allowed tag is not looked at, unless `no-description` names the tag.

```php
<?php

/**
 * @param int $cents never negative
 * @deprecated use Money instead
 */
function format(int $cents): string {}
```

### ❌ PHP: a few words after a tag that the config keeps bare

`no-description` lists the tags that may hold a type and a name only.

```toml
[rules.docblock]
no-description = ["param", "return"]
```

```php
<?php

/** @param int $cents never negative */
function format(int $cents): string {}

/** @return string the price */
function price(): string {}
```

- Line 3: docblock tag @param may hold a type and a name only, not a description (`docblock`)
- Line 6: docblock tag @return may hold a type and a name only, not a description (`docblock`)

### ✅ PHP: bare tags, and words after the others

```toml
[rules.docblock]
no-description = ["param", "return"]
```

```php
<?php

/**
 * @param array<string, int> $rates
 * @return string
 * @deprecated use Money instead
 */
function format(array $rates): string {}
```

### ✅ PHP: the text of a tag goes on, indented

A line that is indented further than the tag belongs to it.

```php
<?php

/**
 * @param int $cents the price in cents,
 *     never negative
 */
function format(int $cents): string {}
```

### ❌ PHP: the text of a tag goes on, not indented

```php
<?php

/**
 * @param int $cents the price in cents,
 * never negative
 */
function format(int $cents): string {}
```

- Line 3: docblocks may hold tags only, not descriptions (`docblock`)

### ❌ PHP: a tag outside the list

```php
<?php

/** @see Money */
final class Price {}

/** @author Someone */
final class Money {}
```

- Line 3: docblock tag @see is not in the allowed tags (`docblock`)
- Line 6: docblock tag @author is not in the allowed tags (`docblock`)

### ✅ PHP: tags of PHPUnit

```php
<?php

/** @covers Price */
final class PriceTest extends TestCase
{
    /**
     * @test
     * @dataProvider prices
     */
    public function formats(int $cents): void {}
}
```

### ✅ PHP: a tag added to the list

`tags` replaces the default list, so name every tag that you use.

```toml
[rules.docblock]
tags = ["param", "return", "var", "throws", "see"]
```

```php
<?php

/** @see Money */
final class Price {}
```

### ✅ PHP: `@inheritDoc`

```php
<?php

final class Price extends Base
{
    /** {@inheritDoc} */
    public function format(): string {}
}
```

### ✅ PHP: tags of Psalm and PHPStan

Every `@psalm-*`, `@phpstan-*` and `@phan-*` is allowed, and so are the tags that Psalm reads without a prefix.

```php
<?php

/**
 * @psalm-type Row = array{currency: string, cents: int}
 * @psalm-immutable
 * @api
 * @no-named-arguments
 */
final class Price
{
    /**
     * @psalm-param non-empty-string $currency
     * @psalm-suppress MixedAssignment
     * @phpstan-return list<int>
     * @param-out int $cents
     */
    public function parse(string $currency, mixed &$cents): array {}
}
```

### ✅ PHP: code that coverage leaves out

`@codeCoverageIgnore` may stand alone or next to other tags.

```php
<?php

/**
 * @param int $cents
 * @codeCoverageIgnore
 */
function dump(int $cents): void {}

// @codeCoverageIgnoreStart
if ($debug) {
    dump(1);
}
// @codeCoverageIgnoreEnd
exit(1); // @codeCoverageIgnore
```

### ❌ PHP: a description below `@codeCoverageIgnore`

```php
<?php

/**
 * @codeCoverageIgnore
 *
 * Prints a price.
 */
function dump(int $cents): void {}
```

- Line 3: docblocks may hold tags only, not descriptions (`docblock`)

### ❌ PHP: `@var` in a comment with one star

`/* */` is a block comment, whatever it holds.

```php
<?php

/* @var int $cents */
$cents = load();
```

- Line 3: block comments are not allowed (`block-comment`)

## Doc comments in JavaScript and TypeScript

The same rule and the same list of tags as in PHP.

### ❌ TypeScript: a description of a function

```ts
/**
 * Reads the config.
 * @param path where the file is
 */
export function load(path: string): Config {}
```

- Line 1: docblocks may hold tags only, not descriptions (`docblock`)

### ❌ TypeScript: a description of a property

```ts
export type Options = {
  /** in milliseconds */
  timeout: number;
};
```

- Line 2: docblocks may hold tags only, not descriptions (`docblock`)

### ✅ TypeScript: tags only

```ts
/**
 * @param path where the file is
 * @returns the parsed config
 */
export function load(path: string): Config {}
```

### ❌ TypeScript: a tag outside the list

```ts
/**
 * @example
 * load("a.toml");
 */
export function load(path: string): Config {}

/** @default 3 */
export const retries = 3;
```

- Line 1: docblock tag @example is not in the allowed tags (`docblock`)
- Line 7: docblock tag @default is not in the allowed tags (`docblock`)

### ❌ JavaScript: a description

```js
/** Adds one. */
function increment(value) {}
```

- Line 1: docblocks may hold tags only, not descriptions (`docblock`)

### ✅ JavaScript: types in JSDoc

```js
/** @type {import("./types").Config} */
export const defaults = { retries: 3 };
```

## Doc comments in Rust

Rust doc comments have no tags, so every one of them is a violation, whatever it says. Switch `docblock` off for the files that need them.

### ❌ Rust: `///` above an item

Consecutive lines are one comment and one violation.

```rs
/// Adds one.
///
/// # Panics
///
/// On overflow.
pub fn increment(value: u8) -> u8 {
    value + 1
}
```

- Line 1: doc comments are not allowed (`docblock`)

### ❌ Rust: `//!` at the top of a file

```rs
//! Formats prices.

pub mod price;
```

- Line 1: doc comments are not allowed (`docblock`)

### ❌ Rust: `/** */`

```rs
/** Adds one. */
pub fn increment(value: u8) -> u8 {
    value + 1
}
```

- Line 1: doc comments are not allowed (`docblock`)

### ✅ Rust: doc comments where the rule is off

```toml
[[overrides]]
files = ["**/*.rs"]
disable = ["docblock"]
```

```rs
//! Formats prices.

/// Adds one.
///
/// On overflow, it panics.
pub fn increment(value: u8) -> u8 {
    value + 1
}
```

### ✅ Rust: `//` above a function

It is a line comment, not a doc comment: up to two lines are fine.

```rs
// The caller must check the upper bound.
fn increment(value: u8) -> u8 {
    value + 1
}
```

## Docstrings in Python

### ✅ Python: a docstring

A docstring is a string, not a comment, so no rule reads it. Its length does not matter.

```py
"""Formats prices."""


def format(cents):
    """Formats a price.

    Args:
        cents: The price in cents.
    """
    return str(cents)
```

### ❌ Python: a description in `#` lines

These lines are comments, and there are more than two.

```py
import os


# Formats a price.
# Takes the price in cents.
# Returns a string.
def format(cents):
    return str(cents)
```

- Line 4: comments are limited to 2 lines (`max-lines`)

## Block comments

### ❌ `/* */` above code

```ts
/* the order must match the API */
const items = load();
```

- Line 1: block comments are not allowed (`block-comment`)

### ❌ `/** */` in a language without docblocks

```hcl
/** The region must not change. */
region = "ap-northeast-1"
```

- Line 1: block comments are not allowed (`block-comment`)

### ✅ `{/* */}` between JSX elements

It is the only way to write a comment there, so it counts as a line comment.

```tsx
const list = (
  <ul>
    {/* the order must match the API */}
    {items}
  </ul>
);
```

### ❌ `/* */` inside a JSX expression

```tsx
const list = <ul>{items /* sorted */}</ul>;
```

- Line 1: block comments are not allowed (`block-comment`)

## Comments above code

### ✅ Up to two lines

```hcl
resource "aws_iam_policy" "main" {
  # Do not remove depends_on: without it,
  # the policy is deleted too early.
  depends_on = [aws_iam_role.main]
}
```

### ❌ Three lines

```sh
set -e
# Do not remove the lock.
# Another job reads it,
# and it would start too early.
touch lock
```

- Line 2: comments are limited to 2 lines (`max-lines`)

### ❌ A header with a blank line below it

```yml
# Settings of the service.

name: app
```

- Line 1: a comment at the top of a file, detached from code, is not allowed (`file-header`)

### ✅ The same comment right above the code

```yml
# Settings of the service.
name: app
```

### ❌ A license header

It is a file header by choice. `directives.extra` lets it through, as below.

```sh
#!/bin/sh
# SPDX-License-Identifier: MIT

set -e
```

- Line 2: a comment at the top of a file, detached from code, is not allowed (`file-header`)

### ✅ A license header that the config allows

```toml
[directives]
extra = ['^SPDX-License-Identifier:']
```

```sh
#!/bin/sh
# SPDX-License-Identifier: MIT

set -e
```

### ❌ A header in a Dockerfile

```dockerfile
# Builds the app.

FROM alpine:3
```

- Line 1: a comment at the top of a file, detached from code, is not allowed (`file-header`)

## Comments at the end of a line

### ✅ A short note on a string, number or date

```toml
timeout = 30 # seconds
region = "ap-northeast-1" # Tokyo
expires = 2027-01-31 # the contract ends
```

### ❌ A note on anything else

```toml
debug = false # only for development
ports = [80, 443] # http and https
```

- Line 1: a trailing comment is allowed only right after a string, number or date literal (`trailing-note`)
- Line 2: a trailing comment is allowed only right after a string, number or date literal (`trailing-note`)

### ❌ A note longer than 60 characters

```py
timeout = 30  # seconds, and the server closes the connection after sixty of them
```

- Line 1: keep a note on a value to a few words (60 characters at most) (`trailing-note`)

### ✅ A note that the config allows

```toml
[[rules.trailing-note.allow]]
code = '^\s*runs-on:'
```

```yml
runs-on: large-runner # 16 cores
```

### ✅ The version of a pinned action

It is a version next to a full commit SHA. Tools such as Renovate read it.

```yml
steps:
  - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
  - uses: actions/cache@3d3c42e5aac5ba805825da76410c181273ba90b1 # v5.0.0 # zizmor: ignore[unpinned-uses]
```

### ❌ Anything else next to an action

```yml
steps:
  - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # latest
  - uses: actions/cache@v5 # v5.0.0
```

- Line 2: a trailing comment is allowed only right after a string, number or date literal (`trailing-note`)
- Line 3: a trailing comment is allowed only right after a string, number or date literal (`trailing-note`)

### ✅ The reason for a permission

```yml
permissions:
  contents: write # push the release tag
  id-token: write # sign the build
```

## Comments that a tool reads

### ✅ A tool directive

It may be a block comment, a docblock or a trailing comment.

```php
<?php

/** @phpstan-ignore-next-line */
$price = load(); // @phpstan-ignore variable.undefined
```

### ✅ A tool directive in a Dockerfile

```dockerfile
# syntax=docker/dockerfile:1
FROM alpine:3
# hadolint ignore=DL3018
RUN apk add curl
```

### ❌ A long reason above a directive

The lines right above a directive are its reason, and two lines are the limit there too.

```ts
const name = load();
// The types of the library are wrong.
// It says number, but it is a string.
// The next version fixes it.
// @ts-expect-error
name.trim();
```

- Line 2: comments are limited to 2 lines (`max-lines`)

## Rules that are off until set

### ❌ A comment without the required words

```toml
[rules.required-pattern]
pattern = '\b(must|never|do not)\b'
```

```ts
// sort the items
items.sort();
```

- Line 1: comment does not match the required pattern `\b(must|never|do not)\b` (`required-pattern`)

### ✅ A comment with the required words

```toml
[rules.required-pattern]
pattern = '\b(must|never|do not)\b'
```

```ts
// the order must match the API
items.sort();
```

### ❌ A comment with forbidden words

```toml
[rules.forbidden-pattern]
patterns = ['\b(previously|used to)\b']
```

```ts
const retries = 3; // previously 5
```

- Line 1: comment matches the forbidden pattern `\b(previously|used to)\b` (`forbidden-pattern`)
