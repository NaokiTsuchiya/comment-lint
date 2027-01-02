# Changelog

## [0.5.0](https://github.com/NaokiTsuchiya/comment-lint/compare/v0.4.0...v0.5.0) (2027-01-02)


### Features

* allow the comments of GitHub Actions without a config ([#64](https://github.com/NaokiTsuchiya/comment-lint/issues/64)) ([fab3cf7](https://github.com/NaokiTsuchiya/comment-lint/commit/fab3cf7c5ab6f135b2d5528c6b5c41ce5a1877fc))


### Bug Fixes

* **deps:** update rust crate tree-sitter-php to 0.26.0 ([#72](https://github.com/NaokiTsuchiya/comment-lint/issues/72)) ([08846c7](https://github.com/NaokiTsuchiya/comment-lint/commit/08846c7cc3e5e12a44fd7772e4ef189826517dd8))

## [0.4.0](https://github.com/NaokiTsuchiya/comment-lint/compare/v0.3.0...v0.4.0) (2026-12-27)


### ⚠ BREAKING CHANGES

* leave docblocks that hold only types out of list ([#59](https://github.com/NaokiTsuchiya/comment-lint/issues/59))
* fail when a syntax error hides comments ([#43](https://github.com/NaokiTsuchiya/comment-lint/issues/43))

### Features

* fail when a syntax error hides comments ([#43](https://github.com/NaokiTsuchiya/comment-lint/issues/43)) ([9a80319](https://github.com/NaokiTsuchiya/comment-lint/commit/9a803199f0408d22a88e388cc246178166994a8b))
* forbid descriptions per docblock tag, allow Psalm and coverage tags ([#33](https://github.com/NaokiTsuchiya/comment-lint/issues/33)) ([4f75d20](https://github.com/NaokiTsuchiya/comment-lint/commit/4f75d200d7d630b9008b3f247a6c950a4e913688))
* leave docblocks that hold only types out of list ([#59](https://github.com/NaokiTsuchiya/comment-lint/issues/59)) ([6292ff5](https://github.com/NaokiTsuchiya/comment-lint/commit/6292ff54343661fe95e234aa8ffbf39775019695))
* read JavaScript and TypeScript with Oxc ([#57](https://github.com/NaokiTsuchiya/comment-lint/issues/57)) ([3af7a15](https://github.com/NaokiTsuchiya/comment-lint/commit/3af7a159f9e2116ce8efa031798164d51f6574af))


### Bug Fixes

* find the heredocs of a Dockerfile as BuildKit does ([#39](https://github.com/NaokiTsuchiya/comment-lint/issues/39)) ([58d3dfc](https://github.com/NaokiTsuchiya/comment-lint/commit/58d3dfc69735d3fca593682cb77d5315c1286214))
* list every comment in one pair of JSX braces ([#47](https://github.com/NaokiTsuchiya/comment-lint/issues/47)) ([b6eb700](https://github.com/NaokiTsuchiya/comment-lint/commit/b6eb700b985bb8cb081d11b4e2e8a38b9faa4fb4))
* read files that were skipped without a message ([#42](https://github.com/NaokiTsuchiya/comment-lint/issues/42)) ([6ff678e](https://github.com/NaokiTsuchiya/comment-lint/commit/6ff678ecf1a1947b0d5cd004a335b3122167273f))


### Performance Improvements

* read files on several threads ([#53](https://github.com/NaokiTsuchiya/comment-lint/issues/53)) ([dbe3f1a](https://github.com/NaokiTsuchiya/comment-lint/commit/dbe3f1ac502dc6b3b2754ae107e2040d1d83acb9))

## [0.3.0](https://github.com/NaokiTsuchiya/comment-lint/compare/v0.2.0...v0.3.0) (2026-12-25)


### Features

* read Python files ([#29](https://github.com/NaokiTsuchiya/comment-lint/issues/29)) ([8c40021](https://github.com/NaokiTsuchiya/comment-lint/commit/8c400210c88e9640c164716ceb2cbd4304df3697))
* read Rust files ([#31](https://github.com/NaokiTsuchiya/comment-lint/issues/31)) ([95e9c7c](https://github.com/NaokiTsuchiya/comment-lint/commit/95e9c7cc8a463a8b0e54dc71ab1d871c9e830534))

## [0.2.0](https://github.com/NaokiTsuchiya/comment-lint/compare/v0.1.0...v0.2.0) (2026-12-24)


### ⚠ BREAKING CHANGES

* list runs of line comments as one, add per-pattern messages ([#23](https://github.com/NaokiTsuchiya/comment-lint/issues/23))

### Features

* list runs of line comments as one, add per-pattern messages ([#23](https://github.com/NaokiTsuchiya/comment-lint/issues/23)) ([d4a3cca](https://github.com/NaokiTsuchiya/comment-lint/commit/d4a3cca51df11c7fb35dfdab52ac850547cc362a))
* read shell scripts and Dockerfiles ([#28](https://github.com/NaokiTsuchiya/comment-lint/issues/28)) ([054e7ea](https://github.com/NaokiTsuchiya/comment-lint/commit/054e7ead441a949fde0bf2b129a676e7c91ffb8b))
* switch rules off by path and accept oxlint, Mago and zizmor comments ([#22](https://github.com/NaokiTsuchiya/comment-lint/issues/22)) ([a03abc9](https://github.com/NaokiTsuchiya/comment-lint/commit/a03abc9eedbc5bda9ed01892a304a414eb441d45))


### Bug Fixes

* allow notes after templates and YAML dates, skip symbolic links ([#21](https://github.com/NaokiTsuchiya/comment-lint/issues/21)) ([7c10bf2](https://github.com/NaokiTsuchiya/comment-lint/commit/7c10bf2b3fd05ebad6a2d48c3a1e65174e3e65a2))
* reject docblock tags that cannot match, annotate syntax errors ([#24](https://github.com/NaokiTsuchiya/comment-lint/issues/24)) ([778bc52](https://github.com/NaokiTsuchiya/comment-lint/commit/778bc52bba23ecf01e2a00bc9648a4f9fc7640f8))
* stop reporting comments that tools or JSX require ([#18](https://github.com/NaokiTsuchiya/comment-lint/issues/18)) ([4352b1b](https://github.com/NaokiTsuchiya/comment-lint/commit/4352b1b6c0b66909a2b4cc7183d17eb9c70b40ef))


### Performance Improvements

* read only changed files with --changed-since, strip the binary ([#27](https://github.com/NaokiTsuchiya/comment-lint/issues/27)) ([9b85c1e](https://github.com/NaokiTsuchiya/comment-lint/commit/9b85c1ef9e9b04dd884550ad66f2899927d7bb97))

## 0.1.0 (2026-12-22)


### Features

* add comment extraction, rules and CLI ([f9e2ad8](https://github.com/NaokiTsuchiya/comment-lint/commit/f9e2ad8d82581e1e9fc4d999da620da1873a0615))
* print JSON as an object with errors and add JSON Schemas ([#12](https://github.com/NaokiTsuchiya/comment-lint/issues/12)) ([e8eb529](https://github.com/NaokiTsuchiya/comment-lint/commit/e8eb529449fe01d48d24ed9a5f2a636fda5e1e18))
* read path arguments as names, not git pathspecs ([#9](https://github.com/NaokiTsuchiya/comment-lint/issues/9)) ([281afb9](https://github.com/NaokiTsuchiya/comment-lint/commit/281afb9355b01a045309c5039ef02c70930a009a))
* search the config up to the repository root ([#10](https://github.com/NaokiTsuchiya/comment-lint/issues/10)) ([439adc6](https://github.com/NaokiTsuchiya/comment-lint/commit/439adc60f57d13ae6dce3ee5c3e22e29887ef0ca))


### Bug Fixes

* exit with code 2 for a missing path when stderr is closed ([#14](https://github.com/NaokiTsuchiya/comment-lint/issues/14)) ([6aeafce](https://github.com/NaokiTsuchiya/comment-lint/commit/6aeafce91b0f18a583aa0c0c6d2634a92362bd42))
* handle diff settings, byte order marks and closed output ([#8](https://github.com/NaokiTsuchiya/comment-lint/issues/8)) ([32a64d0](https://github.com/NaokiTsuchiya/comment-lint/commit/32a64d009d80225585a3dd6c2b0e8ae614c176eb))
