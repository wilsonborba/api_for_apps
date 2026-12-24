# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.15.0] - 2026-12-24

### Added

- *(cortex)* Expose stable desktop release metadata and Linux GUI archive ([`2bab4f2`](https://github.com/wilsonborba/api_for_apps/commit/2bab4f2aaa65312f0afa0346ee33557967ae3ca2))

## [1.14.1] - 2026-12-23

### Added

- Expose macOS installer downloads ([`0238f3c`](https://github.com/wilsonborba/api_for_apps/commit/0238f3c2acb4f767a5cf282f6b405944de1357cb))

## [1.14.0] - 2026-12-23

### Added

- Forward signed-in Annotations voice transcription requests with a dedicated WAV byte limit and a published OpenAPI contract.

## [1.13.0] - 2026-12-20

### Added

- Add `build.rs` emitting `API_FOR_APPS_DEPLOYED_AT` (reads env var or generates an ICT UTC+07:00 ISO-8601 timestamp using `std::time::SystemTime` with zero extra dependencies).
- Add anonymous public `GET /apps/api/v1/version` returning Rule 29 JSON (`message.code: "version_retrieved"`, `message.text: "API gateway version retrieved."`, `data: { app_id: "api_for_apps", version, deployed_at }`) without querying any database.
- Allow anonymous public `GET /apps/{app}/v1/version` across all registered apps (`certifications`, `cortex`, `domain`, `wilson_borba`, `reports`, `annotations`, `autodroid`) in `src/core/defaults.json` and `src/presentation/annotations.rs`.
- Document `GET /apps/api/v1/version` in `src/presentation/assets/openapi.json` and add integration test `gateway_and_registered_apps_expose_public_version_endpoints`.

## [1.12.0] - 2026-12-20

### Changed

- Remove hardcoded Certifications and Annotations Apple download entries from `src/presentation/release_downloads.rs` so they proxy directly to `certifications_api` and `annotations_api`.
- Replace the static `ASSETS` table (versions, tags, byte sizes, SHA-256) for Cortex Apple and Cortex CLI 6-target routes with dynamic GitHub Releases discovery (5-minute TTL cache per repository, draft skipping, stable-over-prerelease preference, SHA-256 from asset `digest` or `SHA256SUMS`, and bytes cache keyed by `(path, sha256)`).
- Allow anonymous public `GET`/`HEAD` on Certifications and Annotations `/downloads/macos`, `/downloads/ios`, `/downloads/macos/development.zip`, and `/downloads/ios/manual.ipa`.

## [1.11.1] - 2026-12-20

### Fixed

- Resolve nested `<workspace>/<source>/<source>` repository inside grouping directories without `.git` in `documentation::refresh()` so stale sibling worktrees (such as `reports/reports-ui-chart-options`) cannot leak removed `/me/` operational routes into live `/openapi.json`.
- Add unit test `central_runtime_ignores_sibling_worktrees_under_grouping_directory`.

## [1.11.0] - 2026-12-20

### Changed

- Add `OPTIONAL_AUTH_PROXY_ROUTES` (`reports`: `GET /projects/*/reports`; `certifications`: `GET /quizzes/*/statistics`), evaluated as `admin -> force_auth -> optional_auth -> public`. Always strips spoofed identity headers and attaches verified identity headers only when a valid `sid` session cookie is present.
- Move AutoDroid owner routes from `/me/engines*` to `/engines` and `/engines/*` (`/me/engines` returns `404`), keep `POST /engines/{id}/heartbeat` and `POST /engines/{id}/commands/{cid}/result` as engine-only Bearer auth, and support dual auth on `POST /engines/{id}/disconnect` (Bearer header for engine disconnect or session + CSRF for owner disconnect).
- Narrow runtime `documentation::refresh()` for `autodroid` to scan only `autodroid/lib/presentation/api/cloud_routes.rs` so local engine routes do not leak into live `/openapi.json`.
- Move Annotations public discovery under `/public/notes*`, `/public/projects/*`, and `/public/authors/*`; move owner routes to root paths (`/notes*`, `/projects*`, `/files*`, `/models*`, `/model_downloads*`, `/transcriptions*`, `/content_jobs*`, `/tasks*`, `/reports/destination`, `/instant/{code}/manager`, `/instant/{code}/visitors`); update `instant_visitors.rs` to call `/instant/{code}/manager`.
- Move Reports user `render_jobs` guard and `x-reports-service-key` stripping from `/me/render_jobs` to `/render_jobs`; move Certifications `/me/certificates` and `/me/quizzes/{id}/summary` to root paths.
- Update OpenAPI specification, descriptions, generator, gateway contracts, and Rust/Python test suites so only `/apps/reports/v1/me` and `/apps/certifications/v1/me/identity` remain under `/me`.

## [1.10.0] - 2026-12-20

### Fixed

- Align AutoDroid `Health`, `Ready`, and `Version` OpenAPI `service` const from `cloud` to `autodroid-cloud`.
- Replace `AutodroidGenericData`, `AutodroidGenericList`, and all untyped `additionalProperties: true` AutoDroid placeholders with 102 concrete typed `Autodroid*` schemas covering 59 AutoDroid v1 paths (70 operations), including Track C cross-network routes, `GET /decisions?status`, `409 Conflict` responses, nullable `UpdateDeviceGroupRequest.description`, and optional `LocalCloudEnrollRequest.csrf_token`.
- Forward validated optional `?limit=` (`0..=256`) on `/logs/stream` in `src/dal/remote/log_source.rs` and `src/presentation/logs.rs`, returning HTTP `422` for invalid values.
- Remove the unreachable `/logs/stream` admin branch in `src/presentation/autodroid.rs`.
- Return HTTP `403 Forbidden` when an authenticated session fails CSRF validation on AutoDroid `/me/*` mutations while keeping HTTP `401` for unauthenticated requests.

## [1.9.0] - 2026-12-19

### Added

- Register the `autodroid` v2 cloud backend on port `8113` in `src/core/apps.json` and `src/core/defaults.json` (native handoff platforms `linux`, `macos`, `freebsd`; exchange allowed apps; route access defaults).
- Add explicit `src/presentation/autodroid.rs` gateway boundary mounted at `/apps/autodroid/v1` with public read-only `GET /health`, `/ready`, and `/version`, owner-session `/me/**` injecting verified `x-uuid` and `x-display-name` and stripping forged headers, enrolled-engine bearer passthrough on `/engines/**`, admin-only `GET /logs/stream` SSE, and `404` for unknown or traversal paths.
- Document all 32 public AutoDroid v1 operations and the `EngineBearer` security scheme in `scripts/generate_docs.py` and `src/presentation/assets/openapi.json`.

## [1.8.0] - Unreleased

### Added

- Serve fixed public manual iOS IPA and development Mac ZIP files for Certifications, Cortex and Annotations through app-scoped GET/HEAD routes. These files do not alter official signed, notarized or store channel availability.
- Serve six immutable Cortex CLI v0.13.2 archives through exact platform routes.
- Restrict upstream requests to pinned GitHub release assets and trusted HTTPS release hosts, without forwarding caller credentials or redirecting clients.
- Verify complete GET size and SHA-256 into a bounded shared byte cache before delivery, support single Range/If-Range responses, and expose exact filenames, size and digest metadata through existing CORS policy.
- Bound transfer concurrency, acquisition and network deadlines. Failed or interrupted transfers never enter the cache and can retry cleanly.

## [1.7.0] - 2026-12-15

### Added

- Permit Certifications installed-app sign-in for macOS and iOS, including iPad, while preserving unsupported-platform, device-secret and ownership checks.
- Expose only reviewed public Apple availability and Mac ZIP byte routes for Certifications and Cortex. Keep unsigned iOS packages and release administration private.
- Expose the read-only Cortex running-version endpoint without broadening other application routes.
- Document verified Apple installation channels and fixed app-scoped download paths. Availability still depends on approved producer configuration and signed releases.

## [1.6.5] - 2026-12-13

### Fixed

- Ensure browser `csrf` cookie `Max-Age` is never shorter than `SESSION_TTL_SECONDS` (`sid` cookie expiry).
- Re-emit the existing non-native session `csrf` cookie on `200 OK` `GET /user/info/v1/` responses when the browser cookie is missing or mismatched, without rotating the cached token.

## [1.6.4] - 2026-12-13

### Changed

- Remove tracked `docs/instant-private-visits.md` and keep `/docs/` ignored in `.gitignore`.
- Move `tools/generate_docs.py` to `scripts/generate_docs.py`, move the six Python test modules from `tools/` to `tests/`, and remove 16 obsolete Python-to-Rust migration scripts.
- Add `/.cache/` to `.gitignore`.
- Update `scripts/install_service.sh` to preserve the committed OpenAPI contract during release installs unless `REFRESH_DOCS=1` is set and to bound Cargo build jobs.

## [1.6.3] - 2026-12-12

### 📚 Documentation

- Document Certifications2.2.0 explicit draft finalization, owner capabilities, answer-key consent and exact-version practice eligibility, keeping other applications' contracts unchanged.
- Correct Certifications neutral preview, publication and authorized Reports-source contracts; preserve ordinary user proxy authorization without adding runtime routes or permissions.

## [1.6.2] - 2026-12-12

### 📚 Documentation

- Document owner attempt certificate read and exact outcomes ([`318f55f`](https://github.com/wilsonborba/api_for_apps/commit/318f55f777a178fe25f67e5b9a98a55b804ec4bd))

### ⚙️ Miscellaneous Tasks

- *(gitflow)* Synchronize gateway v1.6.1 into development ([`5dbdb82`](https://github.com/wilsonborba/api_for_apps/commit/5dbdb825b4b56c140d21bd0ac4786e927d82aa1c))
- *(gitflow)* Synchronize gateway v1.6.1 into feature/main ([`622ffcf`](https://github.com/wilsonborba/api_for_apps/commit/622ffcf8d4e73260c7d5419cfb5bcceb77864edc))
- *(gitflow)* Integrate attempt certificate read contract ([`8ba2a83`](https://github.com/wilsonborba/api_for_apps/commit/8ba2a83fa8ef56fb50146339aae40af004a63336))
- *(gitflow)* Promote owner certificate API contract ([`675f95d`](https://github.com/wilsonborba/api_for_apps/commit/675f95df044672187a185755494d6174cf728c20))
## [1.6.1] - 2026-12-12

### 🐛 Bug Fixes

- *(docs)* Expose owner earned certificate collection contract (#67) ([`46dd336`](https://github.com/wilsonborba/api_for_apps/commit/46dd3361e19938895d76fdd8a16854a57cc2ffba))

### ⚙️ Miscellaneous Tasks

- *(gitflow)* Synchronize gateway v1.6.0 into development ([`d673b8c`](https://github.com/wilsonborba/api_for_apps/commit/d673b8c5962f10e32be43f540b40ddf5a73a6eba))
- *(gitflow)* Synchronize gateway v1.6.0 into feature/main ([`b55fb04`](https://github.com/wilsonborba/api_for_apps/commit/b55fb041c9060e328a357c79a5077b0d5b590f65))
- *(gitflow)* Integrate reviewed Certifications certificate collection contract ([`c79aac8`](https://github.com/wilsonborba/api_for_apps/commit/c79aac8401c5a7581accd43d325d6161f7251d8e))
- *(gitflow)* Promote Certifications collection contract ([`d72711a`](https://github.com/wilsonborba/api_for_apps/commit/d72711a7e3c802a46067b4ac2699cb1bb9b628e7))
- *(release)* Prepare gateway v1.6.1 ([`d4e3cf6`](https://github.com/wilsonborba/api_for_apps/commit/d4e3cf69df4fd8f7c026fada65e194a7ca7d40cc))
- *(release)* Promote gateway v1.6.1 to main ([`8986a66`](https://github.com/wilsonborba/api_for_apps/commit/8986a666c9f2a7edf84d3031956f01db20dac151))
## [1.6.0] - 2026-12-12

### 🚀 Features

- *(certifications)* Register native clients and public app downloads ([`d741a4a`](https://github.com/wilsonborba/api_for_apps/commit/d741a4ad1ed0998195842dabaf32b06e66d5ebe9))
- *(reports)* Proxy render jobs through verified user sessions ([`4446210`](https://github.com/wilsonborba/api_for_apps/commit/444621078f120722b127e7197cb84954cfbcb63a))

### 🐛 Bug Fixes

- *(reports)* Reject ambiguous render job proxy paths ([`4cf0fb9`](https://github.com/wilsonborba/api_for_apps/commit/4cf0fb93e073af85d13e26658a43632f3f5cf667))

### 🚜 Refactor

- *(proxy)* Simplify the protected-header filter ([`b891059`](https://github.com/wilsonborba/api_for_apps/commit/b89105955eb9c6df097622f3d89ef5d4cfd5cb94))

### 📚 Documentation

- *(reports)* Bind the final user-render contract source ([`abc1a92`](https://github.com/wilsonborba/api_for_apps/commit/abc1a92187baeb60365b64d26a225fb06bfb227e))

### ⚙️ Miscellaneous Tasks

- *(gitflow)* Back-merge v1.5.7 into development ([`d45d777`](https://github.com/wilsonborba/api_for_apps/commit/d45d77732d36f2dfa275727448aa5eab225244b1))
- *(gitflow)* Back-merge v1.5.7 into feature/main ([`9121f54`](https://github.com/wilsonborba/api_for_apps/commit/9121f5490d8e25a8c42806b0e661ed90ab31daf6))
- *(release)* Prepare Gateway v1.6.0 candidate ([`48a02c9`](https://github.com/wilsonborba/api_for_apps/commit/48a02c9c9c6b6b0d69409b8e0c4bf7bdb0ced424))
- *(changelog)* Record the final proxy safeguards ([`8c012dc`](https://github.com/wilsonborba/api_for_apps/commit/8c012dcbe05bee48f3614d8c4c99225f57c38f70))
- *(gitflow)* Integrate Certifications delivery and owner-scoped Reports (#78) ([`ac4b821`](https://github.com/wilsonborba/api_for_apps/commit/ac4b821e937316502521748a904835d17459716e))
- *(gitflow)* Promote reviewed gateway routes into development ([`5455f2d`](https://github.com/wilsonborba/api_for_apps/commit/5455f2d0a0711f59699b5d02da03825b874b7dff))
- *(release)* Prepare gateway v1.6.0 ([`572b9f1`](https://github.com/wilsonborba/api_for_apps/commit/572b9f16511d9ca8f8f840fa57fed90ee7f961be))
- *(release)* Promote gateway v1.6.0 to main ([`92e3528`](https://github.com/wilsonborba/api_for_apps/commit/92e3528ae2ef3fcf69e0c4ef6fc1e3f750d6abac))
## [1.5.7] - 2026-12-12

### 🐛 Bug Fixes

- *(annotations)* Apply 3000s upstream timeout to Annotations SSE streams ([`9016ebf`](https://github.com/wilsonborba/api_for_apps/commit/9016ebf2036ceb5409327d1ba9e9bae4a873577d))

### 💼 Other Changes

- Merge branch 'fix/annotations-sse-timeout' into feature/main ([`65aedd7`](https://github.com/wilsonborba/api_for_apps/commit/65aedd74ef58cc13ff67cca21377d861e3f353f5))
- Promote Gateway v1.5.7 ([`061f0cc`](https://github.com/wilsonborba/api_for_apps/commit/061f0cc75576174b3904e37361d9e0ee64d39c5d))
- Merge branch 'release/v1.5.7' into main ([`4b80af4`](https://github.com/wilsonborba/api_for_apps/commit/4b80af4a5d38fdadd158a4f1a6921b15dd63966e))

### ⚙️ Miscellaneous Tasks

- *(gitflow)* Back-merge v1.5.6 into development ([`b4d4093`](https://github.com/wilsonborba/api_for_apps/commit/b4d40938e5c348f3732f7b7302cdbd576b0f3da8))
## [1.5.6] - 2026-12-10

### 💼 Other Changes

- Expose conservative telemetry retry timing to allowed browsers ([`b7469a6`](https://github.com/wilsonborba/api_for_apps/commit/b7469a6bbf037146ce32f6bf7674b7d04b5fcc12))
- Integrate Gateway v1.5.6 ([`9bb0b05`](https://github.com/wilsonborba/api_for_apps/commit/9bb0b05f66bc68de5317fb25dc8ef5ef857b6692))
- Promote Gateway v1.5.6 ([`80f1724`](https://github.com/wilsonborba/api_for_apps/commit/80f1724b7a512bf0577dae9e034f14db0d7c4182))

### ⚙️ Miscellaneous Tasks

- *(gitflow)* Back-merge v1.5.5 into development ([`f065154`](https://github.com/wilsonborba/api_for_apps/commit/f0651542434420bf5b92fd74b6efa63db93a7f9c))
## [1.5.5] - 2026-12-10

### 💼 Other Changes

- Hide unverified internal connector addresses from visitor history ([`78d6387`](https://github.com/wilsonborba/api_for_apps/commit/78d638720728e540ba35fa9f9f06a5edbfaaacc7))
- Integrate Gateway v1.5.5 ([`7c57b24`](https://github.com/wilsonborba/api_for_apps/commit/7c57b24fc1908b864fe6abf52125a3bf45d4b0ea))
- Promote Gateway v1.5.5 ([`92148e8`](https://github.com/wilsonborba/api_for_apps/commit/92148e8c97f5bca68b5448bfa433713a825ec59e))

### ⚙️ Miscellaneous Tasks

- *(gitflow)* Back-merge v1.5.4 into development ([`96c4ff9`](https://github.com/wilsonborba/api_for_apps/commit/96c4ff91f88957e960eca8c22df4d5da1501adab))
## [1.5.4] - 2026-12-10

### 🐛 Bug Fixes

- *(release)* Align embedded gateway version and private visit receipt ([`7db6e11`](https://github.com/wilsonborba/api_for_apps/commit/7db6e1122449ea90468ce94ccce65e50c03d723e))

### 💼 Other Changes

- Integrate Gateway v1.5.4 ([`c5949ae`](https://github.com/wilsonborba/api_for_apps/commit/c5949aec6ba7e333fb9132f1946b5ad1f43bc40d))
- Promote Gateway v1.5.4 ([`2355308`](https://github.com/wilsonborba/api_for_apps/commit/2355308b61b6d6c9d3936a7462d62d03a33408af))

### ⚙️ Miscellaneous Tasks

- *(gitflow)* Back-merge v1.5.3 into development ([`b856eff`](https://github.com/wilsonborba/api_for_apps/commit/b856effc2d6120bb7918abc542c2e1da5f82da12))
## [1.5.3] - 2026-12-10

### 🐛 Bug Fixes

- *(instant)* Bind fresh collected views to private room generation ([`623cd4d`](https://github.com/wilsonborba/api_for_apps/commit/623cd4d25422fa0ceb7dbb895d8b414e2720692f))

### 💼 Other Changes

- Integrate Gateway v1.5.3 ([`94d06be`](https://github.com/wilsonborba/api_for_apps/commit/94d06be09faa3b599a67bca66de5f64e341df179))
- Promote Gateway v1.5.3 ([`edbc674`](https://github.com/wilsonborba/api_for_apps/commit/edbc6746c4f7912746a59c79bc23e1af96be82d9))

### ⚙️ Miscellaneous Tasks

- *(gitflow)* Back-merge v1.5.2 into development ([`a03ff6a`](https://github.com/wilsonborba/api_for_apps/commit/a03ff6a5d3567c4bcd1ef6e7562e162be73248bb))
## [1.5.2] - 2026-12-10

### 🚀 Features

- *(annotations)* Read existing Instant visitors for verified room creator ([`12384a1`](https://github.com/wilsonborba/api_for_apps/commit/12384a120aeff29fb8d93aae6d41498aec011a6f))

### 💼 Other Changes

- Sync the remote 1.4.9 synchronize commit into development ([`3b04e69`](https://github.com/wilsonborba/api_for_apps/commit/3b04e698d016b1f91dbe04b9efa0ae9073e723e3))
- Sync the remote 1.4.9 synchronize commit into feature/main ([`b62af4f`](https://github.com/wilsonborba/api_for_apps/commit/b62af4f8855b733c7f9a74c61cf496adbc614412))
- Integrate Gateway v1.5.2 ([`a7d46ae`](https://github.com/wilsonborba/api_for_apps/commit/a7d46aefec50ffd7695dca971fff7b317a65088b))
- Promote Gateway v1.5.2 ([`08ecd53`](https://github.com/wilsonborba/api_for_apps/commit/08ecd53c63e8ea41434a9e4775e89665afd10316))

### ⚙️ Miscellaneous Tasks

- *(gitflow)* Back-merge v1.5.1 into development ([`8f05ec5`](https://github.com/wilsonborba/api_for_apps/commit/8f05ec54d15b0d77b87f54e99638324d668999ad))
- *(release)* Synchronize api_for_apps 1.4.9 ([`78eb7d4`](https://github.com/wilsonborba/api_for_apps/commit/78eb7d430806ad94dd91a45eaba6bae4b68b8f32))
- *(release)* Synchronize api_for_apps 1.4.9 ([`aca0d84`](https://github.com/wilsonborba/api_for_apps/commit/aca0d843e2dda41f8f881af76bf999d7a40a421e))
## [1.5.1] - 2026-12-09

### 🐛 Bug Fixes

- *(auth)* Accept app_id in the OAuth start contract check (#77) ([`2e26ff9`](https://github.com/wilsonborba/api_for_apps/commit/2e26ff946d01639d417db9f7f033995484441fa1))

### 💼 Other Changes

- Bring the OAuth start app_id fix into development (#77) ([`a48ebae`](https://github.com/wilsonborba/api_for_apps/commit/a48ebaee666cff55bfc93fcd196e3275ea1b7390))
- Release v1.5.1 into main ([`3ad0f0a`](https://github.com/wilsonborba/api_for_apps/commit/3ad0f0a14dbf639497fc9c64c92352c58a561304))

### ⚙️ Miscellaneous Tasks

- *(gitflow)* Back-merge v1.5.0 into development ([`48c5ff4`](https://github.com/wilsonborba/api_for_apps/commit/48c5ff45fa03a1a75491e155dc8a0c60d2bd4a8e))
- *(release)* V1.5.1 ([`7e5d3a5`](https://github.com/wilsonborba/api_for_apps/commit/7e5d3a531f3bcf442714591b8337c6ea806f4060))
## [1.5.0] - 2026-12-09

### 🐛 Bug Fixes

- *(auth)* Read the application as app_id (#76) ([`3725557`](https://github.com/wilsonborba/api_for_apps/commit/37255573c0f1361f7c118af24412e0d4377681d8))

### 💼 Other Changes

- Bring the app_id request field into development (#76) ([`35e7eb0`](https://github.com/wilsonborba/api_for_apps/commit/35e7eb0b35049891c162d8f04cc46cde79894935))
- Release v1.5.0 into main ([`84c43d3`](https://github.com/wilsonborba/api_for_apps/commit/84c43d375ae11b032f4c2b37cee778bf0d9f2941))

### ⚙️ Miscellaneous Tasks

- *(release)* V1.5.0 ([`009e285`](https://github.com/wilsonborba/api_for_apps/commit/009e285ff942292abdfb9c3fbbea0efc15b670cd))
## [1.4.9] - 2026-12-06

### 🚀 Features

- *(cortex)* Add admin proxy protection for Cortex admin routes ([`48787ff`](https://github.com/wilsonborba/api_for_apps/commit/48787ff3e1e1686ccc52494a3e4995ad5de0e31a))

### ⚙️ Miscellaneous Tasks

- *(release)* Synchronize api_for_apps 1.4.8 release ([`6d238ac`](https://github.com/wilsonborba/api_for_apps/commit/6d238acce250f4ff948abefaaba024726a8d5c3b))
- *(release)* Synchronize api_for_apps 1.4.8 release ([`1eacf26`](https://github.com/wilsonborba/api_for_apps/commit/1eacf261cc6ace80bbff716ab527ecd681896ed9))
- *(release)* Synchronize api_for_apps 1.4.8 release ([`6ce880d`](https://github.com/wilsonborba/api_for_apps/commit/6ce880d893e92a8f3b990f6f1d962a78ba018a02))
- *(release)* Promote api_for_apps 1.4.9 to feature/main ([`3e0a37e`](https://github.com/wilsonborba/api_for_apps/commit/3e0a37e9c0c8ee00f9e19c6a52896b5ad44b974d))
- *(release)* Promote api_for_apps 1.4.9 to development ([`0265fc4`](https://github.com/wilsonborba/api_for_apps/commit/0265fc4347bd8e15d6369aebde5c4d59715ce114))
- *(release)* Promote api_for_apps 1.4.9 to release/main ([`d968f06`](https://github.com/wilsonborba/api_for_apps/commit/d968f0656ec673fe203e77c0f84520f10a4e259f))
- *(release)* Promote api_for_apps 1.4.9 to main ([`fbebc6a`](https://github.com/wilsonborba/api_for_apps/commit/fbebc6a3c255defd1915892e3623f2fa38241d5d))
## [1.4.8] - 2026-12-06

### 🐛 Bug Fixes

- *(support)* Isolate FSM attachments by application ([`31dfb45`](https://github.com/wilsonborba/api_for_apps/commit/31dfb45aa43344e9d80d211f024f2f07cebd45e5))

### ⚙️ Miscellaneous Tasks

- *(release)* Synchronize api_for_apps 1.4.7 release ([`0729670`](https://github.com/wilsonborba/api_for_apps/commit/07296703eccfa58ac24e18802ff2c9803cc07625))
- *(release)* Synchronize api_for_apps 1.4.7 release ([`4e144b5`](https://github.com/wilsonborba/api_for_apps/commit/4e144b589d3e337d08482dda6e395b93732e5eb7))
- *(release)* Integrate Support namespace for 1.4.8 on feature/main ([`585f3f9`](https://github.com/wilsonborba/api_for_apps/commit/585f3f9222c0512e5b7e5ca239758564ce2dd3af))
- *(release)* Integrate Support namespace for 1.4.8 on development ([`3c8d202`](https://github.com/wilsonborba/api_for_apps/commit/3c8d202b146598a5a962ea887633ccaf7ae413c8))
- *(release)* Integrate Support namespace for 1.4.8 on release/main ([`74a9e8d`](https://github.com/wilsonborba/api_for_apps/commit/74a9e8d6575d98f203811e9880d03af3b5894214))
- *(release)* Integrate Support namespace for 1.4.8 on main ([`6ac12db`](https://github.com/wilsonborba/api_for_apps/commit/6ac12dba746cc604de72441a5839735c1e64c4d3))
## [1.4.7] - 2026-12-05

### 🐛 Bug Fixes

- *(release)* Integrate api_for_apps 1.4.7 ([`65e7f59`](https://github.com/wilsonborba/api_for_apps/commit/65e7f59b86eb54dc5868a5724c90dc8a2c385010))

### 📚 Documentation

- Publish Cortex remote transcript contract ([`460b982`](https://github.com/wilsonborba/api_for_apps/commit/460b982c47e53dc7d22afda3f1467eb40fef36c6))

### ⚙️ Miscellaneous Tasks

- *(release)* Synchronize api_for_apps 1.4.6 release ([`8209078`](https://github.com/wilsonborba/api_for_apps/commit/820907833ee529d432ad308c65b793c040a58549))
- *(release)* Synchronize api_for_apps 1.4.6 release ([`5c174f4`](https://github.com/wilsonborba/api_for_apps/commit/5c174f40cb563fc90f5359e4af1df57d71650435))
- *(release)* Validate api_for_apps 1.4.7 ([`9105259`](https://github.com/wilsonborba/api_for_apps/commit/91052594675e473b86aea446e26a25f12209e2b9))
- *(release)* Stage api_for_apps 1.4.7 ([`21154c7`](https://github.com/wilsonborba/api_for_apps/commit/21154c781487190259f12da8bca668048d9d93a9))
- *(release)* Prepare api_for_apps 1.4.7 stable release ([`ad9f2d2`](https://github.com/wilsonborba/api_for_apps/commit/ad9f2d2b4de08319d595a266b3f7bf6849295b6a))
- *(release)* Release api_for_apps v1.4.7 ([`7a5aeae`](https://github.com/wilsonborba/api_for_apps/commit/7a5aeaecf90bf3ad0b9f6b1602cddee9a1b5329e))
## [1.4.6] - 2026-12-05

### 🐛 Bug Fixes

- *(release)* Integrate api_for_apps 1.4.6 ([`a0a3bd7`](https://github.com/wilsonborba/api_for_apps/commit/a0a3bd768efb5954cf5f0221157cca7f2e90e534))

### 📚 Documentation

- *(cortex)* Document CLI chat origin ([`b6655b1`](https://github.com/wilsonborba/api_for_apps/commit/b6655b1ed531697f9fbac76f7224ab2fe0d8206c))
- *(cortex)* Publish enum defaults ([`ee50988`](https://github.com/wilsonborba/api_for_apps/commit/ee509888d813422cbe00580b64889a3d51071835))
- *(release)* Record gateway 1.4.6 notes ([`bea5be0`](https://github.com/wilsonborba/api_for_apps/commit/bea5be03453ca4e2804ac84ae384d760a1b891ea))
- *(cortex)* Clarify omitted history origin ([`5ddf535`](https://github.com/wilsonborba/api_for_apps/commit/5ddf53562212b407de2444213b473e4f9a98e99e))
- *(release)* Refresh 1.4.6 notes ([`8cdf442`](https://github.com/wilsonborba/api_for_apps/commit/8cdf442502fbcd805f9b159b30c7946e63fd4282))

### ⚙️ Miscellaneous Tasks

- *(release)* Synchronize api_for_apps 1.4.5 release ([`aac0b5b`](https://github.com/wilsonborba/api_for_apps/commit/aac0b5b9c44eeb86dc0cba18100920f753c0deb4))
- *(release)* Synchronize api_for_apps 1.4.5 release ([`e8dc5a4`](https://github.com/wilsonborba/api_for_apps/commit/e8dc5a4f467867b3da00d9d1311844f1b1595957))
- *(release)* Prepare api_for_apps 1.4.6 metadata ([`224678f`](https://github.com/wilsonborba/api_for_apps/commit/224678fa8f666a76ee653e97e9a27cf22c49d820))
- *(release)* Validate api_for_apps 1.4.6 ([`a5ec098`](https://github.com/wilsonborba/api_for_apps/commit/a5ec09880beb9d9fb4cdda65af8b2cd4554a9a56))
- *(release)* Stage api_for_apps 1.4.6 ([`aae95f5`](https://github.com/wilsonborba/api_for_apps/commit/aae95f5869bab8fe2abfbf2ffcdee3a01b9d43e4))
- *(release)* Prepare api_for_apps 1.4.6 stable release ([`5c6bfa5`](https://github.com/wilsonborba/api_for_apps/commit/5c6bfa5939113c466e67cc48d276a67bc71d31b8))
- *(release)* Release api_for_apps v1.4.6 ([`e6e9e31`](https://github.com/wilsonborba/api_for_apps/commit/e6e9e3111378b1bde8d68e4b388a233f026c10cf))
## [1.4.5] - 2026-12-05

### 🐛 Bug Fixes

- *(release)* Integrate api_for_apps 1.4.5 ([`af90290`](https://github.com/wilsonborba/api_for_apps/commit/af90290c84782bf7a231b78696b36d35c515ec62))

### 📚 Documentation

- *(cortex)* Describe voice and remote CLI payloads ([`2881b77`](https://github.com/wilsonborba/api_for_apps/commit/2881b7772571247f76ed3ed646b3dcc1034df975))
- *(cortex)* Preserve remote event payload contracts ([`425fb0d`](https://github.com/wilsonborba/api_for_apps/commit/425fb0d1524dd5cf5e4b523d14db6065e5a94859))
- *(release)* Update gateway OpenAPI version ([`c96e117`](https://github.com/wilsonborba/api_for_apps/commit/c96e11780de63a29de9ff9e7a07e99f37994a3b7))

### ⚙️ Miscellaneous Tasks

- *(release)* Synchronize gateway 1.4.4 release ([`85b81fb`](https://github.com/wilsonborba/api_for_apps/commit/85b81fbabcfc1ac7eb1233397d393926c7604fca))
- *(release)* Synchronize gateway 1.4.4 release ([`2614925`](https://github.com/wilsonborba/api_for_apps/commit/26149257abf82361ecea474914717aa9d34fa5b0))
- *(release)* Prepare gateway 1.4.5 ([`8590342`](https://github.com/wilsonborba/api_for_apps/commit/8590342901a166a9f00a65b64a953f5a1eba4f0d))
- *(release)* Validate api_for_apps 1.4.5 ([`110f7d2`](https://github.com/wilsonborba/api_for_apps/commit/110f7d22e6193eb45c5aa3361d4a9309ae1d431a))
- *(release)* Stage api_for_apps 1.4.5 ([`62cccb7`](https://github.com/wilsonborba/api_for_apps/commit/62cccb7609b17133ec295949861bf529d79800bf))
- *(release)* Prepare api_for_apps 1.4.5 stable release ([`f797def`](https://github.com/wilsonborba/api_for_apps/commit/f797defd1a9508de8ad20c09429c3361e862a72c))
- *(release)* Release api_for_apps v1.4.5 ([`a7bc050`](https://github.com/wilsonborba/api_for_apps/commit/a7bc0503b281fdd457ef13e04f63e303c900e0ec))
## [1.4.4] - 2026-12-05

### 🐛 Bug Fixes

- *(auth)* Preserve OAuth state through Supabase PKCE redirects ([`5f37b5f`](https://github.com/wilsonborba/api_for_apps/commit/5f37b5f2a8fba87d909ec343cd5ed57227101a8f))
- *(docs)* Synchronize packaged OAuth callback contract and gateway version ([`cab8f6a`](https://github.com/wilsonborba/api_for_apps/commit/cab8f6a8ad8e23496158b28365212192b35fcab2))
- *(auth)* Integrate Google OAuth callback state recovery ([`1a1470f`](https://github.com/wilsonborba/api_for_apps/commit/1a1470fb7f677c83e40631a16725ab230cb86d01))
- *(auth)* Validate gateway 1.4.4 OAuth callback recovery ([`daa8665`](https://github.com/wilsonborba/api_for_apps/commit/daa8665d03837f3cca8b9de45ea3dae91fe7cf39))

### ⚙️ Miscellaneous Tasks

- *(release)* Synchronize gateway 1.4.3 release ([`b1fcb98`](https://github.com/wilsonborba/api_for_apps/commit/b1fcb9879c50c3162babe166e6c32443d8073141))
- *(release)* Synchronize gateway 1.4.3 release ([`e7e969d`](https://github.com/wilsonborba/api_for_apps/commit/e7e969d656ce5ebeefc8ed75950b47d7a1494c28))
- *(release)* Prepare gateway 1.4.4 OAuth callback recovery ([`ef0fd93`](https://github.com/wilsonborba/api_for_apps/commit/ef0fd936fda72c5d3d997aed228896d764a6b34f))
- *(release)* Finalize gateway 1.4.4 release notes ([`67d7454`](https://github.com/wilsonborba/api_for_apps/commit/67d7454b90fc2adaab5b9d532cb617d9cfb27201))
- *(release)* Prepare gateway 1.4.4 stable release ([`6f1d009`](https://github.com/wilsonborba/api_for_apps/commit/6f1d009f4b879fa04b88a34e2e527b90ce5149b2))
- *(release)* Integrate gateway 1.4.4 stable release ([`1ef7313`](https://github.com/wilsonborba/api_for_apps/commit/1ef73135936ad0fed01b3a3568c024d3e50ee538))
- *(release)* Release gateway v1.4.4 ([`9a4c6b8`](https://github.com/wilsonborba/api_for_apps/commit/9a4c6b83f8e75856acf959685f12203bc4628942))
## [1.4.3] - 2026-12-05

### 🐛 Bug Fixes

- *(docs)* Refresh reports producer source inventory ([`aae188c`](https://github.com/wilsonborba/api_for_apps/commit/aae188cef47219ebfff88cc62df780b898800a0a))
- *(runtime)* Exclude gateway-owned ops from producer inventory ([`66daae1`](https://github.com/wilsonborba/api_for_apps/commit/66daae1ba115e6bd2967ba071414a706644b8a67))
- *(docs)* Integrate verified Reports 3.2 producer inventory ([`44faf04`](https://github.com/wilsonborba/api_for_apps/commit/44faf0482a501eaeeee45a35bf34e4f57e83f2f9))
- *(docs)* Integrate gateway 1.4.3 ([`97e2e04`](https://github.com/wilsonborba/api_for_apps/commit/97e2e04fd54917a70e7c57814efe5e44a5567cc9))

### ⚙️ Miscellaneous Tasks

- *(release)* Synchronize gateway 1.4.2 release ([`2835e82`](https://github.com/wilsonborba/api_for_apps/commit/2835e82194d68f450dcf7f3aa1937f1e8ca10e5d))
- *(release)* Prepare gateway 1.4.3 stable release ([`083e282`](https://github.com/wilsonborba/api_for_apps/commit/083e28216ae1e3f291d44c1a9c340bf3b8059385))
- *(release)* Release gateway v1.4.3 ([`a3b2217`](https://github.com/wilsonborba/api_for_apps/commit/a3b221746d2401684f7660c34741acb9d7f823ee))
## [1.4.2] - 2026-12-05

### 🐛 Bug Fixes

- *(docs)* Avoid null routes from unmatched runtime overrides ([`08a1b48`](https://github.com/wilsonborba/api_for_apps/commit/08a1b48747d10ab5853cc48e58670a812f947d9f))
- *(docs)* Integrate safe runtime overrides for gateway 1.4.2 ([`ae12add`](https://github.com/wilsonborba/api_for_apps/commit/ae12addc22bcec6d585d66386825c1132d848723))

### 📚 Documentation

- *(changelog)* Record gateway 1.4.2 correction ([`efb0b2e`](https://github.com/wilsonborba/api_for_apps/commit/efb0b2e17fed1f271a508ad357067f388df07523))

### ⚙️ Miscellaneous Tasks

- *(release)* Synchronize gateway 1.4.1 release metadata ([`e288975`](https://github.com/wilsonborba/api_for_apps/commit/e288975db1e310528b68eb99db03c9ea00ea8428))
- *(release)* Integrate gateway 1.4.2 ([`7702c24`](https://github.com/wilsonborba/api_for_apps/commit/7702c243236029ad8925e2c955c35bc1cb18a8aa))
- *(release)* Prepare gateway 1.4.2 stable release ([`daf6f06`](https://github.com/wilsonborba/api_for_apps/commit/daf6f066d323ca76705c49e529b2f021ae01808c))
- *(release)* Release gateway v1.4.2 ([`7b99b6f`](https://github.com/wilsonborba/api_for_apps/commit/7b99b6f1b0cc781fd3b3bd014dbec8b414436f62))
## [1.4.1] - 2026-12-05

### 🐛 Bug Fixes

- *(runtime)* Preserve verified source inventory ([`395beb2`](https://github.com/wilsonborba/api_for_apps/commit/395beb2c976b36f790bf59736723f89c4d63461a))
- *(docs)* Preserve verified source inventories for gateway 1.4.1 ([`125e248`](https://github.com/wilsonborba/api_for_apps/commit/125e2481baf39a95bc52806f1c6c7a643a441510))

### 📚 Documentation

- *(changelog)* Generate gateway 1.4.1 release notes ([`825e4b3`](https://github.com/wilsonborba/api_for_apps/commit/825e4b3ddf1818bf524886fed05ffa9fcfd771df))

### ⚙️ Miscellaneous Tasks

- *(release)* Synchronize gateway 1.4.0 release ([`4eaaa65`](https://github.com/wilsonborba/api_for_apps/commit/4eaaa653574cbfd7eb15524f789c1f42b5315629))
- *(release)* Integrate gateway 1.4.1 ([`0bcac82`](https://github.com/wilsonborba/api_for_apps/commit/0bcac8299752b4bd55aa0ff2f57ee66a48f5926a))
- *(release)* Prepare gateway 1.4.1 stable release ([`2fad8a3`](https://github.com/wilsonborba/api_for_apps/commit/2fad8a3f4b515c28809af7e7a2fb67759071d1e8))
- *(release)* Release gateway v1.4.1 ([`30cd430`](https://github.com/wilsonborba/api_for_apps/commit/30cd430d71fa700895d6b0462f4e29ba86a5e26c))
## [1.4.0] - 2026-12-05

### 🚀 Features

- *(db)* Add the app catalog schema foundation (#57) ([`ef6480d`](https://github.com/wilsonborba/api_for_apps/commit/ef6480ddb969f50e0e1ce14387db59fdba7179f1))
- *(db)* Merge app catalog foundation (#57) ([`0f84b21`](https://github.com/wilsonborba/api_for_apps/commit/0f84b215706c26d86875861d3f983ecce65e0c32))
- *(logs)* Add admin streams and bounded app recording (#58) ([`a609d8d`](https://github.com/wilsonborba/api_for_apps/commit/a609d8ddda9b8a7f82f47e7448e2588beddc042f))
- *(logs)* Merge protected streams and recording (#58) ([`5d925ec`](https://github.com/wilsonborba/api_for_apps/commit/5d925ec70ee1fe2a99d078c9858f169bcfe8ae4d))
- *(telemetry)* Store frontend errors and usage in relational appdb tables ([`d419aa9`](https://github.com/wilsonborba/api_for_apps/commit/d419aa900678846f835e8c566dffee787892c227))
- *(auth)* Add the installed-app login handoff (#64) ([`b0d04e5`](https://github.com/wilsonborba/api_for_apps/commit/b0d04e5a81a234670013aae51d36342854118378))
- *(auth)* Add purpose-bound browser continuation (#65) ([`ffda80e`](https://github.com/wilsonborba/api_for_apps/commit/ffda80e2ca80f3c38bcbc789daa0de850a741b34))
- *(plans)* Add normalized central Free plan catalog (#66) ([`40e67b9`](https://github.com/wilsonborba/api_for_apps/commit/40e67b9bcfe36b1aa7b9a7282ff7b6091a91c06c))
- *(waitlist)* Add central waitlist and FK-backed support tickets (#57) ([`e9b52c2`](https://github.com/wilsonborba/api_for_apps/commit/e9b52c25b84aa03b909bbf0c9070b95c78aa2fea))
- *(identity)* Forward trusted account display names (#71) ([`e787c4d`](https://github.com/wilsonborba/api_for_apps/commit/e787c4d1845a777e1ae188cb3a47d07df15f6cd1))
- *(annotations)* Expose v2 Annotations gateway routes and update central docs (#73) ([`3ecd5c9`](https://github.com/wilsonborba/api_for_apps/commit/3ecd5c9fc83597ade952cad3f270c750f77a56e3))
- *(auth)* Register Annotations browser origin for session exchange (#74) ([`9478e2a`](https://github.com/wilsonborba/api_for_apps/commit/9478e2a8c7e1c44d8a245cd3d2366375e8ae34dc))
- *(proxy)* Allow app release downloads for annotations ([`0e2794a`](https://github.com/wilsonborba/api_for_apps/commit/0e2794ad566dbef87863e2b207d49490fa70e841))

### 🐛 Bug Fixes

- *(logs)* Enforce the saved log read retention window (#58) ([`4d16a54`](https://github.com/wilsonborba/api_for_apps/commit/4d16a540ac311f724ca14208118cf9ddb5d8891d))
- *(logs)* Redact service keys and specify saved log responses (#58) ([`1d54d01`](https://github.com/wilsonborba/api_for_apps/commit/1d54d01fd34d44c181643f1df3159dc0d029f3bb))
- *(logs)* Merge complete secret filtering and response contracts (#58) ([`14709eb`](https://github.com/wilsonborba/api_for_apps/commit/14709eb3ba5fb8827bb065811a08b72c7c7c90aa))
- *(v2)* Read Cortex v2 logs through SSE (#61) ([`dc2f392`](https://github.com/wilsonborba/api_for_apps/commit/dc2f392c5a55d8732d4b088499c3fb8f4985379c))
- *(v2)* Discover-cortex-rust-contracts (#62) ([`2733d02`](https://github.com/wilsonborba/api_for_apps/commit/2733d02869b392172a85607865e7ea79d4b76ff5))
- *(v2)* Refresh-final-contract-source-hashes (#62) ([`de42829`](https://github.com/wilsonborba/api_for_apps/commit/de4282913196f51b09dae92cb6fec117378fa414))
- *(auth)* Report network refusal and test the Valkey swap path (#64) ([`255e3e1`](https://github.com/wilsonborba/api_for_apps/commit/255e3e1ef3d4e3ffbb36ebd41d6b4e5b619d1ab1))
- *(support)* Add the ticket user foreign key to the support constraints (#57) ([`e43991e`](https://github.com/wilsonborba/api_for_apps/commit/e43991ee68aefe85308979ca31fedf6b92303964))
- *(auth)* Key the rate limiter by the trusted client IP (#69) ([`6d55e42`](https://github.com/wilsonborba/api_for_apps/commit/6d55e421c0c1e35be5dbb7bfaa9a03c4655340ff))
- *(auth)* Add trusted login location and handoff cancellation (#64) ([`3295b80`](https://github.com/wilsonborba/api_for_apps/commit/3295b801c5da17bab982304922e83e4cf94bae32))
- *(proxy)* Strip client permission identity headers (#72) ([`210fbf0`](https://github.com/wilsonborba/api_for_apps/commit/210fbf0781079ad1d9c2f5b788809803749f885c))
- *(db)* Enforce ticket constraints without legacy cleanup (#68) ([`9818990`](https://github.com/wilsonborba/api_for_apps/commit/9818990f7b0c371c91315f34646637d15e5b6134))
- *(exchange)* Remove personal network origins from public annotations defaults (#74) ([`cf83e96`](https://github.com/wilsonborba/api_for_apps/commit/cf83e965843bf96ef5fe14a76a20dd951c99489f))
- *(docs)* Reconcile central gateway contracts, access boundaries, and Cortex/Reports docs (#67) ([`4be1605`](https://github.com/wilsonborba/api_for_apps/commit/4be1605c834e803a772760563e993350b71a616a))
- *(docs#67)* Discover rust certifications routes and update registry to sse ([`47cee3a`](https://github.com/wilsonborba/api_for_apps/commit/47cee3a11b699b4791abceaec8f120283430c0c4))
- *(docs#67)* Make default workspace resolve canonical directory when run from cache worktree ([`95f89bb`](https://github.com/wilsonborba/api_for_apps/commit/95f89bb315ceb318c089ab9378f372025edf33ce))
- *(docs#67)* Align prepared study route response DTO with StudyDetail ([`29b36ef`](https://github.com/wilsonborba/api_for_apps/commit/29b36ef857e9fa46f48c6c173c4d1cf298615154))
- *(docs)* Portable workspace discovery and certifications 43 contracts ([`c184936`](https://github.com/wilsonborba/api_for_apps/commit/c18493616799f959a48e819c37aef6445ee120a3))
- *(docs#67)* Discover owner quiz summary and complete attempt history filters ([`7afc8e3`](https://github.com/wilsonborba/api_for_apps/commit/7afc8e3d3dff318ad9f72afc7703dfdd0fe9ac44))
- *(docs#67)* Resolve dangling local schema references and enforce whole-document integrity ([`d379e55`](https://github.com/wilsonborba/api_for_apps/commit/d379e55005baee4a1cd1b553c52035685ed387a5))
- *(docs#67)* Map annotations instant items to discovered ItemWrite schema ([`deeb113`](https://github.com/wilsonborba/api_for_apps/commit/deeb11368f299856284c81459350dbdd970dce05))
- *(docs#67)* Map annotations prepared certification route to discovered DTOs ([`ecc5beb`](https://github.com/wilsonborba/api_for_apps/commit/ecc5bebf3dd0aaac999a42496656e9cccc8c4f73))
- *(docs#67)* Freeze committed openapi artifact with prepared certification route ([`ee122db`](https://github.com/wilsonborba/api_for_apps/commit/ee122dbdb32af5611cbfb12dbbd48492b9b1d19b))
- *(docs#67)* Document certifications visual jobs, upload, png stream, and deprecate legacy visual ([`ae29879`](https://github.com/wilsonborba/api_for_apps/commit/ae2987940699414a730f30107c98b8e30a71f283))
- *(docs#67)* Bind accepted notes snapshot 7e97d15 and hash 9db4bdb7 ([`bd9bf36`](https://github.com/wilsonborba/api_for_apps/commit/bd9bf36716aeadf4460bef5f526c1d9c8b0014ed))
- *(docs#67)* Document visual admission error responses and remove legacy requestBody ([`fcb91b2`](https://github.com/wilsonborba/api_for_apps/commit/fcb91b2cffe95529fb183ec7b6e2ba38129a9b01))
- *(docs)* Clarify visual upload 400 insertion failure semantics ([`766507b`](https://github.com/wilsonborba/api_for_apps/commit/766507b243d59bcee69be7c8cc40b52c170272f0))
- *(docs#67)* Match dual JSON and multipart sources request formats ([`bee8ba3`](https://github.com/wilsonborba/api_for_apps/commit/bee8ba3cb61dd72e6c05fe1fda46c8fdc612e304))
- *(docs#67)* Regenerate openapi spec with accurate UploadSourceBody semantics ([`3b3432b`](https://github.com/wilsonborba/api_for_apps/commit/3b3432b067fdd024a46e1dac52275f838ed7f783))
- *(docs#67)* Update author question visual GET 200 header to no-store matching backend presentation middleware ([`b9afa65`](https://github.com/wilsonborba/api_for_apps/commit/b9afa65a1758b9a0f6ca4de1766001c70f768cf0))
- *(docs#67)* Describe schema 2 question visual receipt and pinned-attempt contract ([`1ffae16`](https://github.com/wilsonborba/api_for_apps/commit/1ffae16b79ad2a61986f0dcc067f30d5d4be584e))
- *(docs#67)* Bind exact visual upload receipt, attempt visual refs, and generator provenance ([`cde998c`](https://github.com/wilsonborba/api_for_apps/commit/cde998c5be3fc5176f20f90f4681363ef9b4ae64))
- *(docs#67)* Retain accepted V2 routes and parse conditional serde fields ([`f667def`](https://github.com/wilsonborba/api_for_apps/commit/f667defd0c634c7145eef43dfe2f762dfb4d021f))
- *(docs)* Add required headers to cURL samples, Notes 428 status, and Cortex child error statuses ([`769c3b3`](https://github.com/wilsonborba/api_for_apps/commit/769c3b39490089b307a46ff220ef0ce858093784))
- *(docs#67)* Add X-CSRF-Token to support cURL samples, map Notes 409/422 without 412, and add Cortex 403/404 statuses ([`b8291e7`](https://github.com/wilsonborba/api_for_apps/commit/b8291e7a41894b65ad23758d75faf51836eff408))
- *(gateway#67)* Derive trusted x-access-level 1 for key-only admin requests to Certifications ([`1fe5541`](https://github.com/wilsonborba/api_for_apps/commit/1fe554194944b24170cb4f3caf304379a0ea87fa))
- *(proxy)* Classify app downloads as public routes ([`78e5650`](https://github.com/wilsonborba/api_for_apps/commit/78e5650a920c53f2f007d1eb9721204c3202a16a))
- *(docs)* Document Annotations app release downloads ([`0f5d098`](https://github.com/wilsonborba/api_for_apps/commit/0f5d098137462f6ee45d26d3e477e2abf2395948))

### 💼 Other Changes

- Merge remote-tracking branch 'origin/feature/main' into feature/58-log-streams ([`5ebcc29`](https://github.com/wilsonborba/api_for_apps/commit/5ebcc292b39c85d99e7ddace37b7a14459a00152))
- Add relational frontend telemetry (#59) ([`ac0f81d`](https://github.com/wilsonborba/api_for_apps/commit/ac0f81d14f5673ef639fb3776470187be97c865f))
- Update screen_trail telemetry documentation (#63) ([`f37179b`](https://github.com/wilsonborba/api_for_apps/commit/f37179b796e5b5305bb484255b8ee490cd3001b3))
- Add the installed-app login handoff (#64) ([`daa0d7a`](https://github.com/wilsonborba/api_for_apps/commit/daa0d7ad8d7923fc932d953988448d6e1bba41cc))
- Report network refusal and test the Valkey swap path (#64) ([`52db047`](https://github.com/wilsonborba/api_for_apps/commit/52db047960ae0e79e52857bddf3889451665b59c))
- Add installed-app browser continuation (#65) ([`9eea1f3`](https://github.com/wilsonborba/api_for_apps/commit/9eea1f32b9274fa1edceee2b1b4c995998b54f6c))
- Add central Free plan catalog (#66) ([`c534b3e`](https://github.com/wilsonborba/api_for_apps/commit/c534b3e0348ee581c06d055f3d39bcf1e364a68c))
- Add central waitlist and FK-backed support tickets (#57) ([`9d3cec4`](https://github.com/wilsonborba/api_for_apps/commit/9d3cec4fae5790030b8d52d8f8f7b0861b54ef89))
- Add the support ticket user foreign key (#57) ([`ee6997d`](https://github.com/wilsonborba/api_for_apps/commit/ee6997d9231182c899690256b1363133a3903cc3))
- Key the rate limiter by the trusted client IP (#69) ([`3498676`](https://github.com/wilsonborba/api_for_apps/commit/34986760ad1ca0305604be1967258fd70a9d9937))
- Drop dead rate headers in tests and tools (#69) ([`9198b48`](https://github.com/wilsonborba/api_for_apps/commit/9198b4894584d863ecc121ccb7fcb1ab4d8ff40a))
- Forward account display names (#71) ([`e71d355`](https://github.com/wilsonborba/api_for_apps/commit/e71d355c8e1bad62e533b5271d2712eeff36554a))
- Complete login location and cancellation (#64) ([`02d344f`](https://github.com/wilsonborba/api_for_apps/commit/02d344f411b5d9d872a46c7f25957ff5cd77809b))
- Strip client permission identity headers (#72) ([`170eb21`](https://github.com/wilsonborba/api_for_apps/commit/170eb21903cfd5d5bb0dc775826f78e7f3349848))
- Enforce ticket constraints on new writes (#68) ([`30f2964`](https://github.com/wilsonborba/api_for_apps/commit/30f29645925285c42fa0f2a72e8a948ecfae7908))
- Make recording deadline test deterministic (#70) ([`ee8b82f`](https://github.com/wilsonborba/api_for_apps/commit/ee8b82fbe828253dfbb079f6b19724b963e2409a))
- Expose v2 Annotations gateway routes and central docs (#73) ([`70da4a8`](https://github.com/wilsonborba/api_for_apps/commit/70da4a8176f063070c528f121fcaded9117fe3a4))
- Merge branch 'feat/74-annotations-exchange-origin' into feature/main ([`e3bc705`](https://github.com/wilsonborba/api_for_apps/commit/e3bc70513c289dff2d1aabdb300a101112f4334a))
- Merge branch 'fix/74-public-origin-privacy' into feature/main (#74) ([`d49fd73`](https://github.com/wilsonborba/api_for_apps/commit/d49fd7394330ee1407a35edfb8694a27e9657678))
- Merge branch 'fix/67-central-docs' into feature/main (#67) ([`aa9fed3`](https://github.com/wilsonborba/api_for_apps/commit/aa9fed3ebe3fca5308585139357aea5fe1bce0dd))
- Integrate verified app download contracts ([`4ce0274`](https://github.com/wilsonborba/api_for_apps/commit/4ce02742db79da7fb9af29589e080d79ef3ff4af))

### 📚 Documentation

- Record the app catalog foundation (#57) ([`fea5d64`](https://github.com/wilsonborba/api_for_apps/commit/fea5d641f74c648f768ed327b53be4a972ec5e42))
- *(logs)* Record the stream and retention safety locks (#58) ([`64876da`](https://github.com/wilsonborba/api_for_apps/commit/64876da16d1656764bbb7c6c2e6f9fe7748eabc8))
- Consolidate unreleased observability changes (#58) ([`95fbd45`](https://github.com/wilsonborba/api_for_apps/commit/95fbd452a376ff7ad394ea72dfa0805ea3874184))
- *(changelog)* Record relational telemetry changes ([`4389751`](https://github.com/wilsonborba/api_for_apps/commit/438975153cf629f7eca8a9f4596dd1f529cd2198))
- *(telemetry)* Link screen_trail and transport setup (#63) ([`4a8b217`](https://github.com/wilsonborba/api_for_apps/commit/4a8b21721c021570802798ac73baba302b0a3f51))
- *(auth)* Document the installed-app handoff contracts (#64) ([`b207b19`](https://github.com/wilsonborba/api_for_apps/commit/b207b196b48741dccd8603a8bbea2d5021585dcb))
- *(changelog)* Record the installed-app login handoff (#64) ([`a8e186b`](https://github.com/wilsonborba/api_for_apps/commit/a8e186bfa2e45f3a7b7db3da089fd0fe4798443b))
- *(auth)* Document the network refusal answer and Valkey tests (#64) ([`9f9ae24`](https://github.com/wilsonborba/api_for_apps/commit/9f9ae24970e03fccc132ed0cef997fa00b1aa068))
- *(changelog)* Record the handoff review fixes (#64) ([`148a4e1`](https://github.com/wilsonborba/api_for_apps/commit/148a4e17c28ea300ccbf08fee605099dfe8b56a6))
- *(changelog)* Record the trusted rate limit client IP (#69) ([`45b1212`](https://github.com/wilsonborba/api_for_apps/commit/45b12129f8384e5d41b7e336e27d2acb4a0f5d3c))
- *(#67)* Refresh gateway OpenAPI specs and pending-review route docs ([`2feb861`](https://github.com/wilsonborba/api_for_apps/commit/2feb861f6772d9d3f5917a724cffa9481d1ac13d))
- *(#67)* Refresh gateway OpenAPI specs from accepted and held source trees ([`5be5b4a`](https://github.com/wilsonborba/api_for_apps/commit/5be5b4a63fee816eccc360c3ba815f8d8203582f))
- *(gateway)* Pin accepted certifications source and eliminate private fallback paths ([`eb579e8`](https://github.com/wilsonborba/api_for_apps/commit/eb579e873066087a45a09484c728c0973fbb83d8))
- *(gateway)* Resolve Cortex and consumer response contracts ([`f108358`](https://github.com/wilsonborba/api_for_apps/commit/f10835826656a4efdfe72d83d203569365a48432))
- *(gateway#67)* Refresh reviewed OpenAPI artifact ([`e81faad`](https://github.com/wilsonborba/api_for_apps/commit/e81faadb7dcb75e48c0b4e2926730f5b68a55147))
- Integrate reviewed API artifact and source fixes ([`49087a3`](https://github.com/wilsonborba/api_for_apps/commit/49087a358b0231bbffc1414582b2d8c828a77398))
- *(gateway)* Add Cortex tool contracts ([`89d28fb`](https://github.com/wilsonborba/api_for_apps/commit/89d28fba0beb3e431dac04a075ac2a2364b87cde))
- *(gateway)* Use exact heartbeat receipt ([`5973f01`](https://github.com/wilsonborba/api_for_apps/commit/5973f01df8952ff6827bc2431b529c0998e12927))
- *(gateway)* Integrate Cortex agent contracts for 1.4.0 ([`bf2ce23`](https://github.com/wilsonborba/api_for_apps/commit/bf2ce23f863620eb74226f976e9f10d9a69cf4b5))

### 🧪 Testing

- *(logs)* Hide expired rows before the next purge tick (#58) ([`1d4bb84`](https://github.com/wilsonborba/api_for_apps/commit/1d4bb849d46769176ac373a7c4630b21a5a270aa))
- *(auth)* Drop the dead X-Forwarded-For rate key and use the tunnel header in tools (#69) ([`12f4811`](https://github.com/wilsonborba/api_for_apps/commit/12f481197465bd6600db8fe1784c97d30c665275))
- *(logs)* Pause time after recording startup (#70) ([`b54d550`](https://github.com/wilsonborba/api_for_apps/commit/b54d550c1093862638e22d9a98a2f936bb8db837))
- *(proxy)* Format and clean method assertions ([`6014460`](https://github.com/wilsonborba/api_for_apps/commit/6014460fbe046774f3e3f308a4c26e8bf9cd9ce8))

### ⚙️ Miscellaneous Tasks

- *(release)* Synchronize v1.3.0 back to development ([`8c98971`](https://github.com/wilsonborba/api_for_apps/commit/8c989713f99e47b324070250bf7ea9af6659e297))
- *(release)* Synchronize v1.3.0 back to feature main ([`a7ef9a9`](https://github.com/wilsonborba/api_for_apps/commit/a7ef9a9c2b11a48fe8fd8cb050687884fd18d64f))
- Synchronize app catalog with the completed release ([`107bf9d`](https://github.com/wilsonborba/api_for_apps/commit/107bf9db3b41e8aacb30cc8ce7070afc38b973d0))
- *(v2)* Merge #61 read Cortex v2 logs through SSE ([`3b2d9f9`](https://github.com/wilsonborba/api_for_apps/commit/3b2d9f911bb62bf74d5c473fe7ddac81d0cf4871))
- *(v2)* Merge #62 discover-cortex-rust-contracts ([`054168b`](https://github.com/wilsonborba/api_for_apps/commit/054168bca6dc6b973b3db35a67d03ffac95318ea))
- *(v2)* Merge #62 refresh-final-contract-source-hashes ([`1cd2dd8`](https://github.com/wilsonborba/api_for_apps/commit/1cd2dd85bed3a35dbc837baf94fe0c76b36c17b0))
- *(release)* Integrate gateway 1.4.0 ([`805b291`](https://github.com/wilsonborba/api_for_apps/commit/805b291d187167436e3216b35ed7935e1bf93b2d))
- *(release)* Prepare gateway 1.4.0 stable release ([`b32959b`](https://github.com/wilsonborba/api_for_apps/commit/b32959b945b3126015d59beed81f5a9b9fb94425))
- *(release)* Synchronize v1.3.0 back to release/main ([`d5ead8c`](https://github.com/wilsonborba/api_for_apps/commit/d5ead8c494786cb542d310f0050ddfea5cddd3ab))
- *(release)* Preserve gateway release branch history ([`fcad6e1`](https://github.com/wilsonborba/api_for_apps/commit/fcad6e19446a437c097fa0d959a10f25e618f0d6))
- *(release)* Release gateway v1.4.0 ([`1a2482f`](https://github.com/wilsonborba/api_for_apps/commit/1a2482ff15375edf6ecdc1d54f582824f69bcd07))
## [1.3.0] - 2026-10-26

### 🚀 Features

- Register Annotations upstream and browser origin (#53) ([`5589dc1`](https://github.com/wilsonborba/api_for_apps/commit/5589dc168cb9d8b98648e920238448f680936b12))
- Merge Annotations registration (#53) ([`7bf05b5`](https://github.com/wilsonborba/api_for_apps/commit/7bf05b542cb3fb9f17c215ed169348e41f2fcd9c))
- Enforce Annotations admin policy and stream temporary uploads (#54) ([`e7cae84`](https://github.com/wilsonborba/api_for_apps/commit/e7cae843d8f0341e7b837cb08f20edb9622684c4))
- Merge Annotations proxy boundary (#54) ([`e4415fa`](https://github.com/wilsonborba/api_for_apps/commit/e4415fab3bbadc35757df96a07b336858fcf9900))
- Merge Annotations gateway integration (#55) ([`ff6845c`](https://github.com/wilsonborba/api_for_apps/commit/ff6845ccee20708dc0728876dd785fd5f0cadda6))
- Allow public removal of Annotations Instant Share items (#56) ([`2ddd62f`](https://github.com/wilsonborba/api_for_apps/commit/2ddd62f5c345d7d365dfa4bb057f55bd63475116))
- Merge public Instant Share item removal route (#56) ([`9122e25`](https://github.com/wilsonborba/api_for_apps/commit/9122e25dfcf3d4763980aa98268933fa7ff4354c))

### 🐛 Bug Fixes

- *(auth)* Restrict the full user list to administrators (#24) ([`e029354`](https://github.com/wilsonborba/api_for_apps/commit/e029354e3230bd06d7ca4c4ce00202dfd5a4bf47))
- *(auth)* Merge administrator-only user list (#24) ([`175c604`](https://github.com/wilsonborba/api_for_apps/commit/175c60409b859cc829e12d9e4bce49e741a75b13))
- *(proxy)* Never forward client credentials to backends (#25) ([`08a5087`](https://github.com/wilsonborba/api_for_apps/commit/08a5087de0a380e3a7c12672bf4ea08e4061ad16))
- *(proxy)* Merge credential stripping at the gateway boundary (#25) ([`5c8e5e5`](https://github.com/wilsonborba/api_for_apps/commit/5c8e5e5f98ea3408a238069ec3b579457f0515ac))
- *(auth)* Compare admin key and CSRF tokens in constant time (#26) ([`98dc66f`](https://github.com/wilsonborba/api_for_apps/commit/98dc66fa6fcc18c5f05103f47b074d29bbea09b8))
- *(auth)* Merge constant-time secret comparison (#26) ([`160271c`](https://github.com/wilsonborba/api_for_apps/commit/160271c4c9554eb65b491f127f6a5bacd10a055c))

### 🧪 Testing

- Verify Annotations contracts and gateway deployment (#55) ([`38bf317`](https://github.com/wilsonborba/api_for_apps/commit/38bf317fffaa4f0117898c6794345940fd0b792b))
- *(proxy)* Prove the Reports public parent never opens protected children ([`a048299`](https://github.com/wilsonborba/api_for_apps/commit/a0482998e273facc8c279d92b386838e4c5fc403))
- *(proxy)* Merge Reports route policy coverage ([`4ff08d2`](https://github.com/wilsonborba/api_for_apps/commit/4ff08d2828ba5ea8f9f974b18c2945b090a7f65c))

### ⚙️ Miscellaneous Tasks

- *(release)* Synchronize v1.2.1 back to release ([`d850d3d`](https://github.com/wilsonborba/api_for_apps/commit/d850d3deb39ba71b59c3fc4d331518115c9dfd7a))
- *(release)* Synchronize v1.2.1 back to development ([`f278c0f`](https://github.com/wilsonborba/api_for_apps/commit/f278c0fc046abb0e27b34f48cd6089c4393578b4))
- *(release)* Synchronize v1.2.1 back to feature main ([`79cc6ea`](https://github.com/wilsonborba/api_for_apps/commit/79cc6ea1e66879d3f5fc788f0517d9f3982f3317))
- *(release)* Document v1.3.0 Annotations integration ([`911bf36`](https://github.com/wilsonborba/api_for_apps/commit/911bf3661d0d23f0f0c749237553e68d311c5e2f))
- *(docs)* Format secret comparison and refresh central source hashes ([`d451295`](https://github.com/wilsonborba/api_for_apps/commit/d451295e72f35b6f496146a7ca288079a9a21981))
- *(release)* Prepare v1.3.0 changelog ([`470b5cd`](https://github.com/wilsonborba/api_for_apps/commit/470b5cda45591377918fec1449358b457cb9e880))
- *(release)* Merge v1.3.0 changelog ([`7af272b`](https://github.com/wilsonborba/api_for_apps/commit/7af272b94651a2b415d0e108104b1f3b6f5dfc14))
- *(release)* Promote v1.3.0 to development ([`0f4510a`](https://github.com/wilsonborba/api_for_apps/commit/0f4510a0fa20c899b1d714a98d7ae65c6b611dbd))
- *(release)* Prepare v1.3.0 ([`91e0966`](https://github.com/wilsonborba/api_for_apps/commit/91e096652ca350be6fe96aafd8a4b6885dbb9aa0))
- *(release)* Publish v1.3.0 ([`4956613`](https://github.com/wilsonborba/api_for_apps/commit/495661361589a70798c6d0ea076ba583ca7af659))
## [1.2.1] - 2026-10-25

### 🐛 Bug Fixes

- *(api)* Repair OAuth and verse lookup, render Docs once with local assets ([`9a72edf`](https://github.com/wilsonborba/api_for_apps/commit/9a72edf8ab36a9d1d2ae43995f14f9ee7d61407d))
- *(api)* Integrate Rust v1.2.1 corrections and cleanup ([`b2a8d21`](https://github.com/wilsonborba/api_for_apps/commit/b2a8d21f21938c9ae28ada874397d79303dad1cd))

### ⚙️ Miscellaneous Tasks

- *(release)* Synchronize v1.2.0 back to release ([`808f550`](https://github.com/wilsonborba/api_for_apps/commit/808f55060bc31b7a41406f3b67f90249067f28b6))
- *(release)* Synchronize v1.2.0 back to development ([`2ba5aeb`](https://github.com/wilsonborba/api_for_apps/commit/2ba5aebad9dc7df9ab8e5c0dcc1916f1bf125bb9))
- *(release)* Synchronize v1.2.0 back to feature main ([`98aa908`](https://github.com/wilsonborba/api_for_apps/commit/98aa908da32b6f210b3444e0b76443e0a1dc3bcb))
- *(release)* Prepare Rust v1.2.1 bugfix release ([`a528dae`](https://github.com/wilsonborba/api_for_apps/commit/a528dae42556911ae5dfbb38e7b4467b3b0140a9))
- *(release)* Promote Rust v1.2.1 fixes to development ([`57bf01d`](https://github.com/wilsonborba/api_for_apps/commit/57bf01de649bb411c215f22b153a1e2cbda1fcf2))
- *(release)* Prepare Rust v1.2.1 ([`989bb9a`](https://github.com/wilsonborba/api_for_apps/commit/989bb9a9e08d53e44acce9844e7c959b092dcbc3))
- *(release)* Publish Rust v1.2.1 ([`ad833d2`](https://github.com/wilsonborba/api_for_apps/commit/ad833d2d9993a3b6791dcc562d788cca968cfea1))
## [1.2.0] - 2026-10-25

### 🚀 Features

- *(rust)* Port gateway authentication storage and application APIs ([`661c459`](https://github.com/wilsonborba/api_for_apps/commit/661c4594847eb0bf92f0bea34e8e56ea4ba3fa01))
- *(docs)* Refresh central source inventory and verify admin live streams ([`328c892`](https://github.com/wilsonborba/api_for_apps/commit/328c8928fb526fb29ae615aa5af862ff90e1e94c))
- *(docs)* Detect source changes and reload central contracts without downstream specs ([`670bfac`](https://github.com/wilsonborba/api_for_apps/commit/670bfac118010b765213b690eb386180ff5c21d5))

### 🐛 Bug Fixes

- *(contracts)* Infer typed request models and preserve validation errors ([`2fd9dc7`](https://github.com/wilsonborba/api_for_apps/commit/2fd9dc71766217236b16d48ef3c88c470fbb1eb7))
- *(auth)* Preserve support authorization before request validation ([`27cf223`](https://github.com/wilsonborba/api_for_apps/commit/27cf223b3c6d17ae4718d9f22f7e4f0bce4368ab))
- *(verification)* Validate workload responses and initialize branded Scalar explicitly ([`0db1147`](https://github.com/wilsonborba/api_for_apps/commit/0db1147e7453d152e5a3086fbd104c0fb8b45daf))
- *(runtime)* Preserve required configuration and provider identity validation ([`5fffe7f`](https://github.com/wilsonborba/api_for_apps/commit/5fffe7f615f69b98da85c7e9752b0ed302ae93e4))
- *(auth)* Reject empty provider identities and malformed required configuration ([`9c4fff2`](https://github.com/wilsonborba/api_for_apps/commit/9c4fff2bc6e17e8729d2c7c78ded4e8535a86c85))

### 🚜 Refactor

- *(rust)* Retire Python runtime and preserve migration and API contracts ([`d89f9ba`](https://github.com/wilsonborba/api_for_apps/commit/d89f9bacbb72fe033ffbc1383e86492a3aae06b4))
- *(architecture)* Separate Rust adapters and services and verify validation parity ([`21666d5`](https://github.com/wilsonborba/api_for_apps/commit/21666d5e1d093159ebc9a2a5bb32b02e811a1b42))
- *(rust)* Integrate verified gateway migration ([`2dee0ba`](https://github.com/wilsonborba/api_for_apps/commit/2dee0ba1968b1cbdec5e4ee17415debfddeaf60e))

### 📚 Documentation

- *(api)* Verify request examples and session requirements for central contracts ([`2773b67`](https://github.com/wilsonborba/api_for_apps/commit/2773b67860b0595923e01d02943e29528e35eb6d))
- *(api)* Explain API contracts and generate deterministic central documentation ([`958983b`](https://github.com/wilsonborba/api_for_apps/commit/958983bccc2c2312e191e8838bf905514100d5d7))

### 🧪 Testing

- *(migration)* Map Python behavior and record reproducible isolated baseline ([`460bcac`](https://github.com/wilsonborba/api_for_apps/commit/460bcac957b153a29e96b80b2895eb958f85e40e))
- *(migration)* Integrate Python map and baseline tooling ([`6fc39bf`](https://github.com/wilsonborba/api_for_apps/commit/6fc39bf18ee8eec953e01733a84ab9af96b7f3dc))
- *(migration)* Use verified baseline tools for Rust implementation ([`e5d423e`](https://github.com/wilsonborba/api_for_apps/commit/e5d423e473745c6b9f7150c2947a980fc5f1299f))

### ⚙️ Miscellaneous Tasks

- *(release)* Synchronize v1.1.0 back to release ([`089c848`](https://github.com/wilsonborba/api_for_apps/commit/089c8483d5ab98101a6e44965eb17677d7f486ed))
- *(release)* Synchronize v1.1.0 back to development ([`60fe4de`](https://github.com/wilsonborba/api_for_apps/commit/60fe4de668b4445545af5ff7dc63c57a0ee3e174))
- *(release)* Synchronize v1.1.0 back to feature/main ([`92c3968`](https://github.com/wilsonborba/api_for_apps/commit/92c3968e55f67557057fb9d3d0469712c852679e))
- *(release)* Prepare verified Rust v1.2.0 and authentication analysis ([`2e32811`](https://github.com/wilsonborba/api_for_apps/commit/2e3281157bbe7dbc18c4e8b27ad4065c995ab9e8))
- *(release)* Promote verified Rust gateway to development ([`8a7055d`](https://github.com/wilsonborba/api_for_apps/commit/8a7055dc46b7788337e2643605beba93ae289419))
- *(release)* Prepare Rust v1.2.0 release ([`9e2cc75`](https://github.com/wilsonborba/api_for_apps/commit/9e2cc75c487e0a0b91331cca7c72e3b77954dc5f))
- *(release)* Publish Rust v1.2.0 ([`57669be`](https://github.com/wilsonborba/api_for_apps/commit/57669be3e97c129750daad1102f87dd5bb5583ab))
## [1.1.0] - 2026-10-25

### 🚀 Features

- *(security)* Enforce admin authorization for diagnostic, metrics, and log streaming routes ([`0ed733d`](https://github.com/wilsonborba/api_for_apps/commit/0ed733d35e7753836134d4bde6ae6175c7fea264))
- *(security)* Enforce server-only telemetry identity and browser origin validation ([`bd48f6b`](https://github.com/wilsonborba/api_for_apps/commit/bd48f6b96bbbc1c8ac5eda5fff2b6a78f7444fec))
- *(settings)* Add cortex to available apps and register local exchange origins ([`6a30818`](https://github.com/wilsonborba/api_for_apps/commit/6a30818ffba6c17df4f1d0eb86719f4d056b8c09))
- *(proxy)* Integrate domain_api backend and domain frontend into central gateway ([`835e693`](https://github.com/wilsonborba/api_for_apps/commit/835e69326a0d8e0c10b74f04614f90a91ec3c641))
- *(legal)* Implement terms-of-service/privacy-policy acceptance API ([`a7e9762`](https://github.com/wilsonborba/api_for_apps/commit/a7e97621b21b412a8b43d2295e7ce6d48549b843))
- *(telemetry)* Add /v1/client-reports route alias for client error ingestion ([`cf4e6f4`](https://github.com/wilsonborba/api_for_apps/commit/cf4e6f4bdb7b92519fd4e5d6f7b4e62cdffbeea0))
- *(domain)* Proxy /system/health and admin /system/sync-stats routes ([`3d1ab96`](https://github.com/wilsonborba/api_for_apps/commit/3d1ab96c85f528f3407f440120beedd2b1bc2e26))
- *(proxy)* Register wilson_borba_api with public GET and admin-gated mutations ([`53359d9`](https://github.com/wilsonborba/api_for_apps/commit/53359d9ee23ac9a2c5d88919d7be41e78ae27213))
- Proxy reports through headless engine ([`f1f1cb7`](https://github.com/wilsonborba/api_for_apps/commit/f1f1cb756974c4340ea146d53c086c69bd87ff0b))
- *(settings)* Allow the Reports app in the session exchange ([`42ce007`](https://github.com/wilsonborba/api_for_apps/commit/42ce007a4e187c02436bb64a066a7c091f4eaa55))

### 🐛 Bug Fixes

- Per-request cookie domain, remove dead cortex anonymous-auth router ([`cc97afb`](https://github.com/wilsonborba/api_for_apps/commit/cc97afbe86ed2ed1a6aed328f7ced385101f6286))
- Add cortex.asodya.com to the CORS allowlist ([`f04687e`](https://github.com/wilsonborba/api_for_apps/commit/f04687eb4f9510b50d0fbbc4d02959c4cfabade7))
- *(auth)* Add asodya-domain to EXCHANGE_ALLOWED_APPS allowlist ([`c679798`](https://github.com/wilsonborba/api_for_apps/commit/c6797985c04288fcbf8b59a489e50cc7dfe6060a))
- *(auth)* Remove legacy domain key and rely exclusively on asodya-domain ([`515c7de`](https://github.com/wilsonborba/api_for_apps/commit/515c7de11f6e50c668749268cb164a5edad4d0f9))
- *(auth)* Support both domain and asodya-domain in EXCHANGE_ALLOWED_APPS and APP_EXCHANGE_ORIGINS ([`1403625`](https://github.com/wilsonborba/api_for_apps/commit/140362513a074920435a54f62184ae74eefb5d5d))
- *(legal)* Add /legal/status and /legal/accept to FORCE_AUTH_PROXY_ROUTES to pass x-uuid header ([`6896fcf`](https://github.com/wilsonborba/api_for_apps/commit/6896fcf7a68bd25ae6d4592653f2248758559711))
- Allow public reports landing reads ([`3355072`](https://github.com/wilsonborba/api_for_apps/commit/3355072b2dbb522fcfc1656752796548cffb02d9))
- Allow Reports browser CORS preflight ([`625f0b6`](https://github.com/wilsonborba/api_for_apps/commit/625f0b6078e1e40c0d803b160c9ba5e32ba69f91))

### 💼 Other Changes

- Feature/admin-logs-guard into feature/main ([`cd54fb9`](https://github.com/wilsonborba/api_for_apps/commit/cd54fb91ec8cb5abd08670488b39033ff2e3a690))
- Feature/main into development ([`2b89e02`](https://github.com/wilsonborba/api_for_apps/commit/2b89e022b9a0ede0ee9f0721bdddf03db0143776))
- Merge branch 'feature/main' into development ([`1ee4795`](https://github.com/wilsonborba/api_for_apps/commit/1ee479562bfcf117df632d72a5091796f4d8913f))
- Merge branch 'feature/main' into development ([`5e2f7eb`](https://github.com/wilsonborba/api_for_apps/commit/5e2f7ebe7c3ac696b7b8eb9ec06908c7ad834c38))
- Feature/28-domain-gateway-integration into feature/main ([`ea37b1e`](https://github.com/wilsonborba/api_for_apps/commit/ea37b1e85b7c0653804f1032f934acc23d116c37))
- Implement terms-of-service/privacy-policy acceptance API (#29) ([`d5b3627`](https://github.com/wilsonborba/api_for_apps/commit/d5b362722e4213d19e7eda847b78dde2d1617f6a))
- Revert legal-acceptance API, moved to domain_api instead ([`2e3e080`](https://github.com/wilsonborba/api_for_apps/commit/2e3e08026d9145794acf15a78918d96f86f89633))
- Fix/exchange-allowed-apps-allowlist into feature/main ([`05c5af2`](https://github.com/wilsonborba/api_for_apps/commit/05c5af27ba1066512ccd67e9b00be8aca82c8915))
- Fix/remove-domain-legacy-allowlist into feature/main ([`3e6bfac`](https://github.com/wilsonborba/api_for_apps/commit/3e6bfac3c167a0fe5284c65bcb7f3e0ded402cb1))
- Fix/support-both-domain-and-asodya-domain-exchange-apps into feature/main ([`8756368`](https://github.com/wilsonborba/api_for_apps/commit/87563688ddbdb50e9b2ae485a91ec7dc625d55b0))
- Merge branch 'feature/remove-legacy-domain-identifier' into feature/main ([`2f6b300`](https://github.com/wilsonborba/api_for_apps/commit/2f6b30058fd33c0abcbf42c5fd01c7b82fbc4400))
- Merge branch 'feature/main' into development ([`46924cf`](https://github.com/wilsonborba/api_for_apps/commit/46924cf80e0719638b690061e4a963295d024ba3))
- *(gateway)* Force authentication on /projects/*/files* ([`6c271ff`](https://github.com/wilsonborba/api_for_apps/commit/6c271ffc02379ff822d77b72d43a170d28f0cb17))
- Merge branch 'feature/main' into development ([`b720a0b`](https://github.com/wilsonborba/api_for_apps/commit/b720a0b193ef30712926dfcaf554f1552c417239))
- Merge branch 'feature/main' into development ([`9122ea0`](https://github.com/wilsonborba/api_for_apps/commit/9122ea0396d90bc7ca3b6f32cf493bb4e13daa65))
- Merge branch 'feature/wilson-borba-gateway-integration' into feature/main ([`66bafa5`](https://github.com/wilsonborba/api_for_apps/commit/66bafa55f811d5303107923a7aeaa17a432a15f5))
- Merge branch 'feature/reports-exchange' into feature/reports-gateway ([`c5cdbea`](https://github.com/wilsonborba/api_for_apps/commit/c5cdbea996a349ef87f20d3d03ff71fba120f579))
- Merge branch 'feature/reports-gateway' into feature/main ([`02c4201`](https://github.com/wilsonborba/api_for_apps/commit/02c4201b8842b3d073fff692487964aeae68e6fd))

### 🚜 Refactor

- *(security)* Restrict log protection rule strictly to /logs* paths ([`e1a43e5`](https://github.com/wilsonborba/api_for_apps/commit/e1a43e5ff502c791a7c8beed2f5b764986dbd82c))
- *(telemetry)* Consolidate client-error route to /apps/api/v1/client-error and drop legacy db table ([`ecc2317`](https://github.com/wilsonborba/api_for_apps/commit/ecc2317ec21cea1610714b4ff7cc912dccc76e0b))
- Standardize routes under /apps and remove legacy cortex/telemetry aliases ([`8185116`](https://github.com/wilsonborba/api_for_apps/commit/8185116792d4e15a3b6cea604a1c83fc22e1e78c))
- *(auth)* Remove legacy 'domain' app identifier in favor of 'asodya-domain' ([`62f0042`](https://github.com/wilsonborba/api_for_apps/commit/62f00422088db436a1a5f34b733f3d51575a9121))

### 📚 Documentation

- Exclude telemetry, waitlist, and support endpoints from OpenAPI documentation ([`b41a6fb`](https://github.com/wilsonborba/api_for_apps/commit/b41a6fb6549adcb7ac69ae6c8df3fe5f4e55c0b3))

### ⚙️ Miscellaneous Tasks

- *(release)* Merge release/v1.0.0 into main ([`35fb2b8`](https://github.com/wilsonborba/api_for_apps/commit/35fb2b838c98d0607df8d71050968964986bb8c5))
- *(release)* Sync release/v1.0.0 back to release/main ([`f610d8d`](https://github.com/wilsonborba/api_for_apps/commit/f610d8d99589609e8d4a383cae5c352cde354905))
- *(release)* Sync release/v1.0.0 back to development ([`9bf861f`](https://github.com/wilsonborba/api_for_apps/commit/9bf861fa743aa22b77f04035cb307db79e8dfa56))
- *(release)* Sync release/v1.0.0 back to feature/main ([`968f64c`](https://github.com/wilsonborba/api_for_apps/commit/968f64cce91bbbab0240629325550d5c7860304f))
- *(release)* Prepare v1.1.0 release documentation and changelog ([`b48b373`](https://github.com/wilsonborba/api_for_apps/commit/b48b3731904f2107bf5804eb8feb96572b272f74))
- *(release)* Sync release/v1.1.0 back to feature/main ([`ae9e454`](https://github.com/wilsonborba/api_for_apps/commit/ae9e4545d296f8eee8e7052f61251fb86901b18e))
- Regenerate CHANGELOG from conventional commits history ([`960cb21`](https://github.com/wilsonborba/api_for_apps/commit/960cb21134b8bb0a9073b7f3620151b96c5ffb3b))
- *(release)* Prepare verified Python v1.1.0 baseline ([`3a80073`](https://github.com/wilsonborba/api_for_apps/commit/3a8007379eabee0b0b311d8236ffd1670491e7a9))
- *(release)* Integrate Python v1.1.0 baseline ([`a2fb6d2`](https://github.com/wilsonborba/api_for_apps/commit/a2fb6d2503aec21f45626d1fdead4f017fc8a227))
- *(release)* Integrate Python v1.1.0 into development ([`c89e353`](https://github.com/wilsonborba/api_for_apps/commit/c89e353ab837db2e9ce02da0d15988a549f2696b))
- *(release)* Prepare Python v1.1.0 on release ([`d4740b7`](https://github.com/wilsonborba/api_for_apps/commit/d4740b7e9f56d46223002ba73321b70a439a053b))
- *(release)* Publish Python v1.1.0 ([`6053a5e`](https://github.com/wilsonborba/api_for_apps/commit/6053a5ee4ada1cd547e2568edd13145039ff050c))

### ◀️ Revert

- Move legal-acceptance API to domain_api instead of api_for_apps ([`211a97c`](https://github.com/wilsonborba/api_for_apps/commit/211a97cd08ec1022bd83e8a0bf6f2394dd9e35b8))
## [1.0.0] - 2026-09-08

### 🚀 Features

- *(auth)* Implement basic API key auth with protected and open endpoints ([`49cc331`](https://github.com/wilsonborba/api_for_apps/commit/49cc33180eec799d10e0610eed9ee0e48f11a492))
- *(routes)* Organized the initial structures for both entities app and user ([`2dbdfb3`](https://github.com/wilsonborba/api_for_apps/commit/2dbdfb3da26e6b0898a0af6ffec05c5a56c9746b))
- *(db)* Created initial structure for user db connections ([`0a28314`](https://github.com/wilsonborba/api_for_apps/commit/0a283147239a1a7dd1407e5ea5560d94a321d52d))
- *(db)* First query into db from api implemented ([`be23328`](https://github.com/wilsonborba/api_for_apps/commit/be233289a94a49af97b679f9b624b8f2cbb27610))
- *(db)* Improved query of all user with firebase + db integration ([`7249e1f`](https://github.com/wilsonborba/api_for_apps/commit/7249e1f8cab61b0f8c173c9951532bd03ac0b56f))
- *(sync)* Created services/handlers/routes for login and sign ([`5d96c2c`](https://github.com/wilsonborba/api_for_apps/commit/5d96c2cdf86745bd36af8266fdef21e21f2fdd31))
- *(db)* Improved query return for login adding firebase user info ([`ebbd7e4`](https://github.com/wilsonborba/api_for_apps/commit/ebbd7e452aae5828e6c7b3c412f5472ccbc64773))
- *(auth)* Added a limit rate and hashpassword ([`ab3103b`](https://github.com/wilsonborba/api_for_apps/commit/ab3103bb611d8002ef84941b827caf7c8cf0e5cc))
- *(sync)* Created initial endpoint for auth apps ([`80c8e42`](https://github.com/wilsonborba/api_for_apps/commit/80c8e424c3bfe073c91d34171bdcbf6823756015))
- *(auth)* Added a local proxy apps services redirect ([`10e061c`](https://github.com/wilsonborba/api_for_apps/commit/10e061c9a9bc3aa6acd75ff2f22e953f99ce8e97))
- *(sync)* Initial communication with righ sync/auth process ([`fd0aa98`](https://github.com/wilsonborba/api_for_apps/commit/fd0aa989252d62ab5b8ece126bd6029d0085d0ca))
- *(sync)* Implemented a user id redirect for localhost api ([`aa67af0`](https://github.com/wilsonborba/api_for_apps/commit/aa67af032cfc2ff06d03025a4a179ca22af85428))
- *(app)* Fixed proxy timeout ([`7490c57`](https://github.com/wilsonborba/api_for_apps/commit/7490c570e3e26b1e6b051c7ef4956c533913ee69))
- *(user)* Patch some info about the user ([`7c8dee4`](https://github.com/wilsonborba/api_for_apps/commit/7c8dee4f8f978950dc73413acea3dab64fd09b40))
- *(user)* Created new routes info about user ([`add6e62`](https://github.com/wilsonborba/api_for_apps/commit/add6e62ec40eb3a9247ee9a17fce115912d48671))
- *(proxy)* Improved to return the same code status proxied ([`a4f8f6b`](https://github.com/wilsonborba/api_for_apps/commit/a4f8f6b4246400f73b868fb61d4a66e685456331))
- *(auth)* Changed a hardcode string that was wrong ([`e4c8d69`](https://github.com/wilsonborba/api_for_apps/commit/e4c8d69e7815999db1ac1edfd517742dcc1eb7a6))
- *(routes)* Added public route allow list for api proxy ([`e58f085`](https://github.com/wilsonborba/api_for_apps/commit/e58f08588543bf202a8506e7df3c280ca88c74ac))
- *(auth)* Add Supabase session exchange endpoint ([`1350152`](https://github.com/wilsonborba/api_for_apps/commit/1350152603da19c63760c3a7a42e01624510d709))
- *(auth)* Streamline auth flow and add error reporting\n\nRefs #5\nRefs #6\nRefs #7\nRefs #8 ([`f5d70ac`](https://github.com/wilsonborba/api_for_apps/commit/f5d70acf6a3d13c249a877aea0cc7e8a31bea9ab))
- *(auth)* Merge backend-driven auth and report intake\n\nCloses #5\nCloses #6\nCloses #7\nCloses #8 ([`7bc35e4`](https://github.com/wilsonborba/api_for_apps/commit/7bc35e412ba6a8724a465dc540aa1e90e71dc90d))
- *(dal)* Add Alembic migrations ([`cd6fffe`](https://github.com/wilsonborba/api_for_apps/commit/cd6fffe6a93b165b0cd51281322cb824dc5377fc))
- *(waitlist)* Add extensible public route gateway ([`391ca00`](https://github.com/wilsonborba/api_for_apps/commit/391ca00d4143f633282378cbb6858c25718c5411))
- *(support)* Add cross-app support ticket system ([`e3b5d04`](https://github.com/wilsonborba/api_for_apps/commit/e3b5d0447e4982abf96f0de63934e62d68bac9db))
- *(support)* Wire real FSM upload for ticket attachments ([`34ee6c3`](https://github.com/wilsonborba/api_for_apps/commit/34ee6c35c9c7953ef959bab1de98226774f76b71))
- *(support)* Implement admin authorization via existing access_level ([`a451f5f`](https://github.com/wilsonborba/api_for_apps/commit/a451f5fa6700870c3335626144891675cc4b0767))
- *(proxy)* Add cortex_api proxy with client app attestation ([`69883e1`](https://github.com/wilsonborba/api_for_apps/commit/69883e1404625b68f32dbf119e9e69a569fd64b9))
- *(docs)* Replace Swagger with branded Scalar API reference at /docs ([`cdd1bb7`](https://github.com/wilsonborba/api_for_apps/commit/cdd1bb7f1f614a9f5e49bf5db61e31ddd835e2bd))
- *(telemetry)* Client error ingestion pipeline with CouchDB persistence and Redis rate limiting (#22) ([`3c40b62`](https://github.com/wilsonborba/api_for_apps/commit/3c40b626066e313db4935aa9016461de6c315fb0))

### 🐛 Bug Fixes

- *(db)* Adjusted load token from json ([`98ee44b`](https://github.com/wilsonborba/api_for_apps/commit/98ee44b8527bf80a31bbd8dede84cc6c7834c73f))
- *(auth)* No api key on headers ([`296a68c`](https://github.com/wilsonborba/api_for_apps/commit/296a68c13f9b8c6220439d070fb5cfc8c22198fd))
- *(auth)* Try block to avoid 500 code ([`5e6b2a2`](https://github.com/wilsonborba/api_for_apps/commit/5e6b2a22024b1b4147b9c6fd4291306123241bbb))
- *(proxy)* Fixed query params  for quiz api ([`fb000ac`](https://github.com/wilsonborba/api_for_apps/commit/fb000ac29977ade7bc2124aa0a8592b90db50e2e))
- *(routes)* Returning sucessful parsed data into string ([`7dba907`](https://github.com/wilsonborba/api_for_apps/commit/7dba9075ffb99c26d478530ad8e046245fabbfce))
- *(route)* Fixed parsing token ([`cd201c2`](https://github.com/wilsonborba/api_for_apps/commit/cd201c22f9cf23935d040d92196fc46a9fb7c6c6))
- *(handlers)* Added some changes that i forgot ([`a7ffd35`](https://github.com/wilsonborba/api_for_apps/commit/a7ffd3540cc2b14fd11ed8ff216b0d22cedcc68d))
- *(auth)* Forgot to add the accesslevel 3 ([`9476dac`](https://github.com/wilsonborba/api_for_apps/commit/9476dac9d259a10502afa1da03516adae1a669cd))
- *(runtime)* Use Cloudflare production origins ([`46bee36`](https://github.com/wilsonborba/api_for_apps/commit/46bee36e9d1b9597053db6025346fb29ff92d227))
- *(runtime)* Merge Cloudflare production origin correction ([`cce2174`](https://github.com/wilsonborba/api_for_apps/commit/cce2174ffd7dce8b8f3a1124f03d77f847166313))
- *(dal)* Adopt existing error-report table ([`7c8d0b3`](https://github.com/wilsonborba/api_for_apps/commit/7c8d0b31efd84b5f0e513d7118694126cccc2871))
- *(auth)* Use Supabase server secret key ([`0668647`](https://github.com/wilsonborba/api_for_apps/commit/0668647b2d1e12d0d1344fc0746c452e1fc4548e))
- *(auth)* Preserve initiating app through OAuth ([`35c18f0`](https://github.com/wilsonborba/api_for_apps/commit/35c18f098ddaf611b1a8dccfc4e5bd6c8bb92205))
- *(auth)* Restrict exchange to approved app origins ([`b6b46ad`](https://github.com/wilsonborba/api_for_apps/commit/b6b46ad9c001d18cb151f4a2611461b180d44bed))
- Read Supabase password tokens from response root ([`6e88af5`](https://github.com/wilsonborba/api_for_apps/commit/6e88af5b9f461347ac08f40d946d03d82aeeb1b6))
- Restore Redis session lookup in app proxy ([`f5a0756`](https://github.com/wilsonborba/api_for_apps/commit/f5a075604b6723646358dc8c924843dc3f4bc93a))
- Expose Supabase password reset rejection ([`adbc8a6`](https://github.com/wilsonborba/api_for_apps/commit/adbc8a6955cf8e83ed2451c14baf682ed5b4e98a))
- Keep password reset provider detail in server logs ([`463d062`](https://github.com/wilsonborba/api_for_apps/commit/463d06281a87afe3a7f577c4040688e71b3e931b))
- *(cors)* Expand CORS allow_origin_regex for local network IPs and handle preflight headers ([`8b7c581`](https://github.com/wilsonborba/api_for_apps/commit/8b7c58165ec69e911aa0491c32f3226c036c523d))
- *(support)* Mount support router under /apps/{app}/v1/support ([`93a18f5`](https://github.com/wilsonborba/api_for_apps/commit/93a18f5b73af03bacf78cfce6db9a2048fd664b4))
- *(exchange)* Register cortex in SSO exchange allowlist ([`806870f`](https://github.com/wilsonborba/api_for_apps/commit/806870f538ad57d97844b6003c048e672cb211c3))

### 💼 Other Changes

- Initial commit ([`000f399`](https://github.com/wilsonborba/api_for_apps/commit/000f399c26cb9ec497d2014f999473f39a79aca3))
- Allow fallback to user auth when admin key invalid ([`a2d23f0`](https://github.com/wilsonborba/api_for_apps/commit/a2d23f051d8a8a58165bae45211be0b01221c47a))
- Add public proxy allowlist for unauthenticated routes ([`d3da5e8`](https://github.com/wilsonborba/api_for_apps/commit/d3da5e8868fb91b658fd279c2f7ffa69fe490492))
- Merge pull request #1 from wilsonborba/codex/implement-public-proxy-for-local-api

Allow public proxy allowlist for unauthenticated routes ([`8e98b8f`](https://github.com/wilsonborba/api_for_apps/commit/8e98b8fa94b81322216f15cd798f1ce1aa822de0))
- Merge branch 'feature/main' into codex/implement-public-proxy-for-local-api-vq4pn4 ([`a6cf99a`](https://github.com/wilsonborba/api_for_apps/commit/a6cf99a37907bbc2cae5cc1358e531a367cbb42d))
- Merge pull request #2 from wilsonborba/codex/implement-public-proxy-for-local-api-vq4pn4

Allow public proxy allowlist and fall back to user auth on invalid admin key ([`09a0839`](https://github.com/wilsonborba/api_for_apps/commit/09a0839b535566e9e2df004064481984a775f6ad))
- Centralize Supabase session exchange ([`d2515f7`](https://github.com/wilsonborba/api_for_apps/commit/d2515f70166afbd68864c3c99f27e508a77a4e9f))
- Add DAL Alembic migrations ([`d197571`](https://github.com/wilsonborba/api_for_apps/commit/d19757147989ead3f779922b11096f599046b496))
- Replace requirements with pyproject ([`5df6415`](https://github.com/wilsonborba/api_for_apps/commit/5df64159c19dae08bf0d2095ce3e898f41362274))
- Replace requirements with pyproject ([`6aa0d00`](https://github.com/wilsonborba/api_for_apps/commit/6aa0d00c4e9bd06eabc50f462ce7708bb6d1d5de))
- Adopt existing error-report table ([`d68589e`](https://github.com/wilsonborba/api_for_apps/commit/d68589eb637bae9ec175967b948cb6f9ea88742a))
- Use Supabase server secret key ([`049b938`](https://github.com/wilsonborba/api_for_apps/commit/049b93887a99926d9c2202188a666a8fe49f0f2d))
- Preserve initiating app through OAuth ([`5e0df93`](https://github.com/wilsonborba/api_for_apps/commit/5e0df93fee1a80c265a76b051d179c742c29dbd2))
- Restrict exchange to approved app origins ([`a510fc8`](https://github.com/wilsonborba/api_for_apps/commit/a510fc844e6117a6aaa2ffcb40d01f3fb452edc6))
- Read Supabase password tokens from response root ([`d29ad22`](https://github.com/wilsonborba/api_for_apps/commit/d29ad22782ef27bfbacd3b780c3e57e5f59a71fd))
- Restore Redis session lookup in app proxy ([`bc2ce55`](https://github.com/wilsonborba/api_for_apps/commit/bc2ce553268d2bcb741b4c88f397f2f236a03c9c))
- Expose Supabase password reset rejection ([`91f53fa`](https://github.com/wilsonborba/api_for_apps/commit/91f53fa809bfe8f4df9203ee8374f85d44c1dfd4))
- Keep password reset provider detail server-side ([`d1322ad`](https://github.com/wilsonborba/api_for_apps/commit/d1322add2719e04a5b46f345e0a41e27eae23dba))
- Add public Certifications waitlist gateway ([`9a4fbed`](https://github.com/wilsonborba/api_for_apps/commit/9a4fbede736698af0ec9d997a73cf7b8bd5da6fc))
- Add cross-app support ticket system ([`3fecda4`](https://github.com/wilsonborba/api_for_apps/commit/3fecda4bcec632373e840fbc9de2c9c57bec3905))
- Mount support router under /apps/{app}/v1/support ([`7a91c78`](https://github.com/wilsonborba/api_for_apps/commit/7a91c78a23cc36b6b5cffb45cbb6cc16a71ae835))
- Single role-scoped support endpoint at /apps/support/v1 ([`47ba54c`](https://github.com/wilsonborba/api_for_apps/commit/47ba54c80930c6abea2dc5e8df14bc812bbf7690))
- Merge feature/support-fsm-attachments into feature/main ([`68dfb46`](https://github.com/wilsonborba/api_for_apps/commit/68dfb4640175ab11633602adc199de70f82f56e3))
- Merge feature/support-admin-authorization into feature/main ([`5e63da5`](https://github.com/wilsonborba/api_for_apps/commit/5e63da5390893207b87a01fe5001068d48a445e5))
- Feature/19-cortex-proxy-attestation into feature/main ([`521cd74`](https://github.com/wilsonborba/api_for_apps/commit/521cd746945b8a2093dfde9e778ccc1242eedaa9))
- Fix/21-register-cortex-exchange-app into feature/main ([`6033a83`](https://github.com/wilsonborba/api_for_apps/commit/6033a83c068f0a02fc3d4b85db19448d85a29b09))
- Merge branch 'feature/main' into development ([`0c8b242`](https://github.com/wilsonborba/api_for_apps/commit/0c8b2422448845049553cabedc1ca8a2c371e2da))

### 🚜 Refactor

- *(auth)* Distinguish app context from exchange token ([`2d8d88e`](https://github.com/wilsonborba/api_for_apps/commit/2d8d88ecb3c0c4cfd56319124193fd8005d7311c))
- *(auth)* Centralize Supabase session exchange ([`2cbbd00`](https://github.com/wilsonborba/api_for_apps/commit/2cbbd0001f4e28c509103e6a23849aff5bc926c9))
- *(support)* Single role-scoped endpoint at /apps/support/v1 ([`ba07d5b`](https://github.com/wilsonborba/api_for_apps/commit/ba07d5bbdebbd07210853196742814651bb20d2e))

### ⚙️ Miscellaneous Tasks

- *(env)* Created initial env struct for api/middleware ([`6af55b8`](https://github.com/wilsonborba/api_for_apps/commit/6af55b815faed0d91278e89e664454ad97489fe5))
- *(env)* Created initial route for testing ([`09ac46e`](https://github.com/wilsonborba/api_for_apps/commit/09ac46e80b9f2207b883fbb1f764b04c7785aba1))
- *(docs)* Missed commit the changelog file ([`e5a1052`](https://github.com/wilsonborba/api_for_apps/commit/e5a1052f5179e2781b16ba226b70ea15767e6a52))
- *(release)* Adjusted the bash run application for prod and dev ([`91a9b4f`](https://github.com/wilsonborba/api_for_apps/commit/91a9b4f3b7da55750364d0b00ff2b617db4dcd97))
- *(release)* Created a install bash script for systemctl service ([`abb4f38`](https://github.com/wilsonborba/api_for_apps/commit/abb4f38a250c1cd43265fa2a73b56e33277c9499))
- *(runtime)* Configure gateway endpoints ([`9333df6`](https://github.com/wilsonborba/api_for_apps/commit/9333df625604befb9f9c513b426cba768b4d8380))
- *(runtime)* Merge gateway endpoint configuration ([`33c0eea`](https://github.com/wilsonborba/api_for_apps/commit/33c0eea0a24855cd78389b3c8ef11aac31ce9912))
- *(release)* Prepare v1.0.0 release documentation and changelog ([`0b65639`](https://github.com/wilsonborba/api_for_apps/commit/0b65639b13806dc583c4b3daa70784c466580754))
<!-- generated by git-cliff -->
