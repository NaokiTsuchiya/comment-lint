# Tool directives

<!-- INSTA_UPDATE=always cargo test directives_page writes this file from src/directive.rs -->

The comments that are built in, with examples. They are exempt from every rule but `forbidden-pattern`, in every language.

## GitHub Actions

| Tool | Examples |
| --- | --- |
| arbitre, actionlint | `# arbitre ignore=unpinned-uses`<br>`# actionlint ignore=SC2086`<br>`# jactionlint ignore=unpinned-uses` |
| zizmor | `# zizmor: ignore[artipacked]` |

## Terraform

| Tool | Examples |
| --- | --- |
| TFLint | `# tflint-ignore: terraform_unused_declarations`<br>`# tflint-ignore-file: terraform_unused_declarations` |
| Trivy, tfsec | `# trivy:ignore:AVD-AWS-0057`<br>`# tfsec:ignore:aws-s3-enable-versioning` |
| Checkov | `# checkov:skip=CKV_AWS_20: the bucket is public` |

## Dockerfile

| Tool | Examples |
| --- | --- |
| BuildKit | `# syntax=docker/dockerfile:1`<br>`# escape=\`<br>`# check=skip=all`<br>`# check=error=true` |
| hadolint | `# hadolint ignore=DL3018`<br>`# hadolint global ignore=DL3018`<br>`# hadolint shell=bash` |

## Shell

| Tool | Examples |
| --- | --- |
| ShellCheck | `# shellcheck disable=SC2086`<br>`# shellcheck enable=quote-safe-variables`<br>`# shellcheck external-sources=true`<br>`# shellcheck source=lib.sh`<br>`# shellcheck source-path=SCRIPTDIR`<br>`# shellcheck shell=bash` |

## YAML and TOML

| Tool | Examples |
| --- | --- |
| yamllint | `# yamllint disable-line rule:line-length`<br>`# yamllint enable` |
| YAML Language Server | `# yaml-language-server: $schema=https://example.com/a.json` |
| Taplo, Tombi | `#:schema https://example.com/a.json` |

## JavaScript and TypeScript

| Tool | Examples |
| --- | --- |
| TypeScript | `// @ts-expect-error`<br>`// @ts-ignore`<br>`// @ts-nocheck`<br>`// @ts-check`<br>`/// <reference types="node" />`<br>`/// <amd-module name="a" />` |
| Biome | `// biome-ignore lint/suspicious/noExplicitAny: boundary`<br>`// biome-ignore-all lint: generated`<br>`// biome-ignore-start lint: generated`<br>`// biome-ignore-end lint: generated` |
| Oxlint | `// oxlint-disable-next-line no-console`<br>`// oxlint-enable no-console` |
| ESLint | `// eslint-disable-next-line no-console`<br>`/* eslint-enable no-console */`<br>`/* eslint-env node */` |
| Prettier | `// prettier-ignore` |
| Istanbul, c8, V8 | `/* istanbul ignore next */`<br>`/* c8 ignore next */`<br>`/* v8 ignore next */` |
| Jest, Vitest | `/** @jest-environment jsdom */`<br>`/** @jest-config {} */`<br>`// @vitest-environment jsdom`<br>`// @vitest-config {}` |
| Bundlers | `/* @__PURE__ */`<br>`/* #__NO_SIDE_EFFECTS__ */`<br>`/* webpackChunkName: "a" */`<br>`/* turbopackIgnore: true */`<br>`/* @vite-ignore */` |
| JSX | `/** @jsx h */`<br>`/** @jsxRuntime classic */`<br>`/** @jsxImportSource preact */`<br>`/** @jsxFrag Fragment */` |

## PHP

| Tool | Examples |
| --- | --- |
| PHPStan | `// @phpstan-ignore variable.undefined` |
| Psalm, Phan | `/** @psalm-suppress MixedAssignment */`<br>`/** @phan-suppress PhanTypeMismatchReturn */` |
| Mago | `// @mago-ignore lint:no-empty`<br>`// @mago-expect lint:no-empty` |
| PHP_CodeSniffer | `// phpcs:ignore`<br>`// phpcs:disable`<br>`// phpcs:enable` |
| PHPUnit | `// @codeCoverageIgnoreStart`<br>`// @codeCoverageIgnoreEnd`<br>`/** @codeCoverageIgnore */` |

## Python

| Tool | Examples |
| --- | --- |
| Ruff, Flake8 | `# noqa: F401`<br>`# ruff: noqa`<br>`# flake8: noqa`<br>`# ruff: ignore[F401]`<br>`# ruff: file-ignore[F401]`<br>`# ruff: disable[F401]`<br>`# ruff: enable[F401]` |
| isort | `# isort: skip`<br>`# isort: skip_file`<br>`# isort: on`<br>`# isort: off`<br>`# isort: split` |
| Black, YAPF | `# fmt: on`<br>`# fmt: off`<br>`# fmt: skip`<br>`# yapf: disable`<br>`# yapf: enable` |
| Type checkers | `# type: ignore[arg-type]`<br>`# ty: ignore`<br>`# pyright: ignore`<br>`# pyrefly: ignore`<br>`# pyright: strict`<br>`# mypy: disable-error-code=attr-defined` |
| Pylint | `# pylint: disable=no-member`<br>`# pylint: enable=no-member`<br>`# pylint: disable-next=no-member`<br>`# pylint: skip-file` |
| coverage.py | `# pragma: no cover`<br>`# pragma: no branch` |
| Bandit | `# nosec B602` |
| Encoding | `# -*- coding: utf-8 -*-`<br>`# coding: utf-8` |
| Inline script metadata | `# /// script`<br>`# dependencies = []`<br>`# ///` |

## Any language

| Tool | Examples |
| --- | --- |
| Renovate | `// renovate: datasource=npm depName=vite` |
| JetBrains IDEs | `// noinspection JSUnusedGlobalSymbols` |
