# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.17.2] - 2026-12-27

### Bug Fixes

- Resolve PostgreSQL column types dynamically in `Database::find()` and `Database::write()` `UPDATE` so `defaultdb_support_ticket.id` casts cleanly as `uuid` instead of `text`

### Features

- Add public Parallax release download metadata and binary proxy routes (`/apps/parallax/v1/downloads/{linux-amd64,macos-arm64,macos-x64,quest}`) with `.sha256` sidecar support

### Security

- Scrub remaining internal rule numbers and authorization expression prose from public OpenAPI and contract JSON assets

## [1.17.1] - 2026-12-27

### Security

- Sanitize public OpenAPI, contract JSON assets, `defaults.json`, and documentation to remove internal environment variables, proxy headers, network matching thresholds, backend vendor names, and private LAN IPs (`AS3.SECURITY.OPENAPI.01`)

## [1.17.0] - 2026-12-27

### Features

- *(gateway)* Expose Tasks public download proxy routes ([`11b5073`](https://github.com/wilsonborba/api_for_apps/commit/11b5073d50dddf19df56aaf7460360c7d078d2bb))

### Other Changes

- Merge pull request #119 from wilsonborba/feature/118-tasks-download-proxy

feat(gateway): expose Tasks public download proxy routes ([`29205fc`](https://github.com/wilsonborba/api_for_apps/commit/29205fc7b3f34ab7587a173080673ee2ae894d40))

### Miscellaneous Tasks

- *(gitflow)* Back-merge v1.16.2 into development ([`ce69574`](https://github.com/wilsonborba/api_for_apps/commit/ce695740ce7782e751ece448cc38a1bad07898b6))
- *(gitflow)* Back-merge v1.16.2 into feature/main ([`b5bd7ac`](https://github.com/wilsonborba/api_for_apps/commit/b5bd7ac84d6d2dccf5b194cc76f4af7e0b84e4e9))
## [1.16.2] - 2026-12-26

### Bug Fixes

- *(profile)* Add Redis avatar cache, versioned URLs, and CORS/CORP headers ([`2c6e709`](https://github.com/wilsonborba/api_for_apps/commit/2c6e709c9478733de36d61669218752f84d83f1f))
- *(docs)* Minimize gateway_contracts.json diff for profile and avatar routes ([`8ae0373`](https://github.com/wilsonborba/api_for_apps/commit/8ae037329f2edc2c0160600a79d232cdc6deaf27))

### Other Changes

- Merge pull request #117 from wilsonborba/feature/116-avatar-cache-cors-persistence

fix(profile): add Redis avatar cache, versioned URLs, and CORS/CORP headers ([`7b48093`](https://github.com/wilsonborba/api_for_apps/commit/7b48093aabe815e9c2963745394caff5a9b7da5e))

### Miscellaneous Tasks

- *(gitflow)* Back-merge v1.16.1 into development ([`9499daf`](https://github.com/wilsonborba/api_for_apps/commit/9499daf1e204f8d9d8defb2d774d9ab90065fe89))
- *(gitflow)* Back-merge v1.16.1 into feature/main ([`b110efe`](https://github.com/wilsonborba/api_for_apps/commit/b110efef8ce14f3b0bdaf6cd606b6048e2260880))
- *(gitflow)* Promote feature/main to development for v1.16.2 ([`738282f`](https://github.com/wilsonborba/api_for_apps/commit/738282fe17cf14f6a12beccb0c6f442439442a06))
- *(release)* Publish v1.16.2 ([`33ccf04`](https://github.com/wilsonborba/api_for_apps/commit/33ccf047e83b0cbb6d29649a219f6a4c973d2d3d))
## [1.16.1] - 2026-12-26

### Bug Fixes

- *(catalog)* Register parallax app and origin in exchange allowlist ([`00e7495`](https://github.com/wilsonborba/api_for_apps/commit/00e74951a8771b25002a35b3f652ca5facc717d3))

### Other Changes

- Merge pull request #115 from wilsonborba/feature/114-register-parallax-origin

fix(catalog): register parallax app and origin in exchange allowlist ([`f421bc1`](https://github.com/wilsonborba/api_for_apps/commit/f421bc1a9e85a029671d41078a742d7de53db52d))

### Miscellaneous Tasks

- *(gitflow)* Back-merge v1.16.0 into development ([`bb4c0a8`](https://github.com/wilsonborba/api_for_apps/commit/bb4c0a8db69606cb0cd4f954123c55abe1e0d32b))
- *(gitflow)* Back-merge v1.16.0 into feature/main ([`9a92b89`](https://github.com/wilsonborba/api_for_apps/commit/9a92b899a6ad289746ce70df6dac97d5016383d0))
- *(gitflow)* Promote feature/main to development for v1.16.1 ([`42f6eff`](https://github.com/wilsonborba/api_for_apps/commit/42f6effe8818609a92e186d6872e19f93a8845b3))
- *(release)* Publish v1.16.1 ([`119f6a2`](https://github.com/wilsonborba/api_for_apps/commit/119f6a23cbad7660c463b59bfd3f48d29fa9e99b))
## [1.16.0] - 2026-12-26

### Features

- *(tasks)* Register tasks backend upstream, proxy routes, public task route, live logs, and central docs ([`1224fce`](https://github.com/wilsonborba/api_for_apps/commit/1224fce5945a7b52c2318caffb265e364bba82df))
- *(annotations)* Allow authenticated POST /tasks/* proxy routes and sync OpenAPI for AI drafts ([`b8558e1`](https://github.com/wilsonborba/api_for_apps/commit/b8558e1c2566bcddbdb47d95d79012876cdf66bd))
- *(admin)* Add waitlist CRUD and import, user patch, and platform rules ([`d3d22de`](https://github.com/wilsonborba/api_for_apps/commit/d3d22def5e5ff50b30c54963cc497257607a6742))
- *(support)* Add ticket metadata migration, attachment stream, status/update/internal-notes routes, and reports lifecycle events ([`995828f`](https://github.com/wilsonborba/api_for_apps/commit/995828fef36ef1085cf068e0c6807637e896d416))
- *(profile)* Add user_profile_details migration, /user/profile/v1/, and /user/avatar/v1/ FSM endpoints ([`c19e3bc`](https://github.com/wilsonborba/api_for_apps/commit/c19e3bc5c9bf43f835e13122bd9cdf27af457847))
- *(catalog)* Register supports, profile, admin, and oryzelo apps and exchange origins ([`787f5c0`](https://github.com/wilsonborba/api_for_apps/commit/787f5c0151c50cc13d190f1351499fa7533e43f2))

### Bug Fixes

- *(admin)* Expose waitlist user_uuid_id, clean contract diff, and sync feature/main ([`6a07650`](https://github.com/wilsonborba/api_for_apps/commit/6a07650b906102d9f6d4e21948b012f5752715b3))
- *(gateway)* Allow public domain landing cache routes and sync OpenAPI ([`4af62fe`](https://github.com/wilsonborba/api_for_apps/commit/4af62fe81db523a4f658241e98af32d1005b4d5d))

### Other Changes

- Merge pull request #101 from wilsonborba/feature/100-tasks-gateway-registration

feat(tasks): register tasks backend upstream, proxy routes, public task route, live logs, and central docs ([`e33820c`](https://github.com/wilsonborba/api_for_apps/commit/e33820c979dcd6cd0a9718bbe033d746389d18d9))
- Merge pull request #103 from wilsonborba/feature/102-annotations-task-draft-routes

feat(annotations): allow authenticated POST /tasks/* proxy routes and sync OpenAPI for AI drafts ([`02ade48`](https://github.com/wilsonborba/api_for_apps/commit/02ade489ad07902b06fcfaea2bb93d149e8edea5))
- Merge pull request #108 from wilsonborba/feature/104-register-v3-apps

feat(catalog): register supports, profile, admin, and oryzelo apps and exchange origins (ASB.1) ([`64d860c`](https://github.com/wilsonborba/api_for_apps/commit/64d860c2be3e1de7d8db8c68830b1c3a8f8c7827))
- Merge pull request #109 from wilsonborba/feature/105-user-profile-avatar

feat(profile): add user_profile_details migration, /user/profile/v1/, and /user/avatar/v1/ FSM endpoints ([`8eb399f`](https://github.com/wilsonborba/api_for_apps/commit/8eb399f606df41ab8b211fd6f4f615a26879f2aa))
- Merge pull request #110 from wilsonborba/feature/106-support-metadata-attachments

feat(support): add ticket metadata migration, attachment stream, status/update/internal-notes, and reports events ([`c099b3e`](https://github.com/wilsonborba/api_for_apps/commit/c099b3e4bac55079a47d08e98fc584f6ed7f039d))
- Merge pull request #111 from wilsonborba/feature/107-admin-waitlist-users-rules

feat(admin): add waitlist CRUD and import, user patch, and platform rules (#107) ([`6727959`](https://github.com/wilsonborba/api_for_apps/commit/6727959fbad10d6d6537db0d8a082ea7dfaf5543))
- Merge pull request #113 from wilsonborba/feature/112-domain-public-routes-openapi

fix(gateway): allow public domain landing cache routes and sync OpenAPI ([`f91a695`](https://github.com/wilsonborba/api_for_apps/commit/f91a695bc66586cfda7974c5a9e4f2ea3e23044c))

### Miscellaneous Tasks

- *(gitflow)* Synchronize development with v1.15.1 ([`152917b`](https://github.com/wilsonborba/api_for_apps/commit/152917b54c25e1d12d1f85264d94f9f0a5838983))
- *(gitflow)* Synchronize feature line with v1.15.1 ([`62536c3`](https://github.com/wilsonborba/api_for_apps/commit/62536c30c5a2c67b6e710cb8dea574dd2d137ddc))
- Merge feature/main into feature/105-user-profile-avatar ([`aefa167`](https://github.com/wilsonborba/api_for_apps/commit/aefa167628180a571a19beb364dd82f798e8bb49))
- *(support)* Sync feature/106-support-metadata-attachments with origin/feature/main ([`8b6fbf6`](https://github.com/wilsonborba/api_for_apps/commit/8b6fbf68ffb27a583d241e5582723f7917a7c3cb))
- *(gitflow)* Promote feature/main to development for v1.16.0 ([`6baec3f`](https://github.com/wilsonborba/api_for_apps/commit/6baec3fa92c1dad85a9f02db26a686badf276d58))
- *(release)* Publish v1.16.0 ([`51729d4`](https://github.com/wilsonborba/api_for_apps/commit/51729d4637a75c7a4e400ebc301b60567b0a7681))
## [1.15.1] - 2026-12-26

### Bug Fixes

- *(oauth)* Strip leaked Supabase params and set prompt=select_account for Google (#99) ([`8d07af2`](https://github.com/wilsonborba/api_for_apps/commit/8d07af2b4f8d1afc13dfa19010ef2b9ab7cf0877))

### Other Changes

- Integrate Google OAuth redirect cleanup (#99) ([`c356947`](https://github.com/wilsonborba/api_for_apps/commit/c356947faf797d02d17d0ab4ba67dadd27b1cd58))

### Miscellaneous Tasks

- *(gitflow)* Synchronize development with v1.15.0 ([`e7d04d6`](https://github.com/wilsonborba/api_for_apps/commit/e7d04d69b4eb331296db317a5f6825042ec8eb92))
- *(gitflow)* Synchronize feature line with v1.15.0 ([`0df07c7`](https://github.com/wilsonborba/api_for_apps/commit/0df07c7a86ec857e601d1b21d0a7284a99ac5c4f))
- *(gitflow)* Promote feature/main to development for v1.15.1 ([`99d9e3e`](https://github.com/wilsonborba/api_for_apps/commit/99d9e3e52d88883e0cd8eef0b4eeab14ec53b227))
- *(release)* Publish v1.15.1 ([`967dad3`](https://github.com/wilsonborba/api_for_apps/commit/967dad3cfb2285f96a0f1cd2191d86ab22d7b71f))
## [1.15.0] - 2026-12-24

### Features

- *(cortex)* Expose stable desktop release metadata and Linux GUI archive ([`2bab4f2`](https://github.com/wilsonborba/api_for_apps/commit/2bab4f2aaa65312f0afa0346ee33557967ae3ca2))

### Other Changes

- Merge pull request #98 from wilsonborba/feature/97-cortex-desktop-downloads

feat(cortex): expose stable desktop releases and verified Linux GUI archive ([`a8ef8fc`](https://github.com/wilsonborba/api_for_apps/commit/a8ef8fcaccd24c3779a9047f632ce8d40534f526))

### Miscellaneous Tasks

- *(gitflow)* Synchronize development with v1.14.1 ([`073afdf`](https://github.com/wilsonborba/api_for_apps/commit/073afdfa6d1153713205dc12bbed181546b6d5eb))
- *(gitflow)* Synchronize feature line with v1.14.1 ([`41b1fcc`](https://github.com/wilsonborba/api_for_apps/commit/41b1fccc658574402ed86af0d1a5d7489d5cc587))
- *(gitflow)* Promote feature/main to development for v1.15.0 ([`10f4213`](https://github.com/wilsonborba/api_for_apps/commit/10f42137c4b25ce4dc8528e4d75f5ae78c2ea55f))
- *(release)* Publish v1.15.0 ([`a35f9f8`](https://github.com/wilsonborba/api_for_apps/commit/a35f9f897d25471b25be6e3eafa2ec056f9eeab5))
## [1.14.1] - 2026-12-23

### Features

- *(annotations)* Expose macOS installer downloads ([`0238f3c`](https://github.com/wilsonborba/api_for_apps/commit/0238f3c2acb4f767a5cf282f6b405944de1357cb))

### Other Changes

- Merge pull request #96 from wilsonborba/feature/95-annotations-macos-installer

Expose the Annotations macOS installer through the gateway ([`30e1253`](https://github.com/wilsonborba/api_for_apps/commit/30e1253940bf33392ec560a986af27591f199e41))

### Miscellaneous Tasks

- *(gitflow)* Synchronize development with v1.14.0 ([`8458443`](https://github.com/wilsonborba/api_for_apps/commit/8458443585ca10e5d3699629816fc6c45e59f3a3))
- *(gitflow)* Synchronize feature line with v1.14.0 ([`4f8a82c`](https://github.com/wilsonborba/api_for_apps/commit/4f8a82cfd6e25944edd0faf2cd659cb4f143bb6a))
- *(gitflow)* Promote feature/main to development for v1.14.1 ([`29fd171`](https://github.com/wilsonborba/api_for_apps/commit/29fd171f7fcbb87d5ebae10a8cd6749963ccf8e6))
- *(release)* Publish v1.14.1 ([`19f01ef`](https://github.com/wilsonborba/api_for_apps/commit/19f01ef989626b2f08dac1d7bf8c3fa9ade7d8b7))
## [1.14.0] - 2026-12-23

### Other Changes

- Forward authenticated Annotations voice transcription ([`8b3e7c2`](https://github.com/wilsonborba/api_for_apps/commit/8b3e7c2113942bce683d12c906312cbd29dedbff))
- Document the voice transcription response envelope ([`b61d079`](https://github.com/wilsonborba/api_for_apps/commit/b61d079d09260303da969883b726dc7f1e643785))
- Publish the generated voice API contract ([`6f4768c`](https://github.com/wilsonborba/api_for_apps/commit/6f4768cecfb5aeb04723c178dd583334e0fdd15f))
- Merge pull request #94 from wilsonborba/feature/annotations-voice-transcription

Forward authenticated Annotations voice transcription ([`c4f8d5a`](https://github.com/wilsonborba/api_for_apps/commit/c4f8d5aa3e9607e283cf02289bfebcbf3d80ed2d))

### Miscellaneous Tasks

- *(gitflow)* Synchronize development with v1.13.0 ([`8ab2489`](https://github.com/wilsonborba/api_for_apps/commit/8ab24891ce6185c85147ff3a153ecd7438577a6a))
- *(gitflow)* Synchronize feature line with v1.13.0 ([`8c835a9`](https://github.com/wilsonborba/api_for_apps/commit/8c835a991221afa29141b6511453ce42f5640921))
- *(gitflow)* Promote feature/main to development for v1.14.0 ([`8780e36`](https://github.com/wilsonborba/api_for_apps/commit/8780e3613f60863ab8d69626f96348af8940ab9c))
- *(release)* Publish v1.14.0 ([`92b14b4`](https://github.com/wilsonborba/api_for_apps/commit/92b14b49df3c64ae7e5d13132b298b8f82b029dd))
## [1.13.0] - 2026-12-19

### Features

- *(version)* Add Rule 29 gateway /version and public app /version allowlists ([`a20c731`](https://github.com/wilsonborba/api_for_apps/commit/a20c7315279ae5522e68dad81e05c0fd2d49613f))

### Other Changes

- Merge pull request #92 from wilsonborba/feat/rule29-version-endpoints

feat(version): add Rule 29 gateway /version and public app /version allowlists ([`5861bc4`](https://github.com/wilsonborba/api_for_apps/commit/5861bc45704a21fc00c445d0fbc9e18be93ce36d))

### Miscellaneous Tasks

- *(gitflow)* Synchronize development with v1.12.0 ([`1c0b653`](https://github.com/wilsonborba/api_for_apps/commit/1c0b653d7f3ebe3f64134c3ad697a767cb3bd1b8))
- *(gitflow)* Synchronize feature line with v1.12.0 ([`fe7e9d0`](https://github.com/wilsonborba/api_for_apps/commit/fe7e9d011a6526249d88286731aa5e3d0c05080d))
- *(gitflow)* Promote feature/main to development for v1.13.0 ([`53fcaa8`](https://github.com/wilsonborba/api_for_apps/commit/53fcaa863843dd569062a5c9b7d9140e3ccbc870))
- *(release)* Publish v1.13.0 ([`a6c361a`](https://github.com/wilsonborba/api_for_apps/commit/a6c361a2078fc701d4273ab8de7dceee056dfabb))
## [1.12.0] - 2026-12-19

### Features

- *(downloads)* Resolve Cortex releases dynamically and proxy app Apple downloads ([`8b237ef`](https://github.com/wilsonborba/api_for_apps/commit/8b237ef7116d6f73796bc6c7dbcbff6ef86e2ccf))

### Other Changes

- Merge pull request #91 from wilsonborba/feat/dynamic-release-downloads

feat(downloads): resolve Cortex releases dynamically and proxy app Apple downloads ([`5b99d61`](https://github.com/wilsonborba/api_for_apps/commit/5b99d611158333ab8c5d962d64ee2a6b34383352))

### Miscellaneous Tasks

- *(gitflow)* Synchronize development with v1.11.1 ([`ea582b1`](https://github.com/wilsonborba/api_for_apps/commit/ea582b14679ad540552e9fd963c73944fa3e411c))
- *(gitflow)* Synchronize feature line with v1.11.1 ([`3ca71e2`](https://github.com/wilsonborba/api_for_apps/commit/3ca71e275704933be7a288e4a6c95436165b3a91))
- *(gitflow)* Promote feature/main to development for v1.12.0 ([`133c050`](https://github.com/wilsonborba/api_for_apps/commit/133c05041249f454d0b875ebe9e50542baffbd1e))
- *(release)* Publish v1.12.0 ([`eea5e92`](https://github.com/wilsonborba/api_for_apps/commit/eea5e92b5f9e82ac18e4ab3aac83f88875e99887))
## [1.11.1] - 2026-12-19

### Bug Fixes

- *(docs)* Resolve nested repository under grouping directory in runtime scan ([`d4d569e`](https://github.com/wilsonborba/api_for_apps/commit/d4d569e4725a41eeaf0f3dd3b6eac4b72be6b4d4))

### Other Changes

- Merge pull request #90 from wilsonborba/fix/reports-grouping-dir-scan

fix(docs): resolve nested repository under grouping directory in runtime scan ([`491bfcb`](https://github.com/wilsonborba/api_for_apps/commit/491bfcb5cde972a7340ea4d72cff16c77203b21d))

### Miscellaneous Tasks

- *(gitflow)* Synchronize development with v1.11.0 ([`a3f0422`](https://github.com/wilsonborba/api_for_apps/commit/a3f042255901eaddfcee070ba3e1817fcb47c151))
- *(gitflow)* Synchronize feature line with v1.11.0 ([`4b2dbb0`](https://github.com/wilsonborba/api_for_apps/commit/4b2dbb086ee51fc91068d0f2570eda3fc22d1157))
- *(gitflow)* Promote feature/main to development for v1.11.1 ([`9395d87`](https://github.com/wilsonborba/api_for_apps/commit/9395d87c739ff7c926c945028fb7099019cbb174))
- *(release)* Publish v1.11.1 ([`191a8fa`](https://github.com/wilsonborba/api_for_apps/commit/191a8fa8ab4b7ed070513897e991a5d041b1b951))
## [1.11.0] - 2026-12-19

### Other Changes

- Merge pull request #89 from wilsonborba/feature/88-remove-me-routes

refactor(api): remove /me/ operational routes and add optional-auth proxy rules ([`00bc4e5`](https://github.com/wilsonborba/api_for_apps/commit/00bc4e5a54be583212baa801120044c53fd19720))

### Refactor

- *(api)* Remove /me/ operational routes and add optional-auth proxy rules ([`f284e04`](https://github.com/wilsonborba/api_for_apps/commit/f284e0452f547bfb62a28f83d3771a04179e5424))

### Miscellaneous Tasks

- *(gitflow)* Synchronize development with v1.10.0 ([`eea7ffb`](https://github.com/wilsonborba/api_for_apps/commit/eea7ffb7f643d7fb3a04354c7813eeae25875878))
- *(gitflow)* Synchronize feature line with v1.10.0 ([`58bf0ba`](https://github.com/wilsonborba/api_for_apps/commit/58bf0ba3c3bf34cd9ad7d91b970fc131c128914c))
- *(gitflow)* Promote feature/main to development for v1.11.0 ([`7da377b`](https://github.com/wilsonborba/api_for_apps/commit/7da377bb4db29223110d4dd3968c59e44c64438e))
- *(release)* Publish v1.11.0 ([`128b995`](https://github.com/wilsonborba/api_for_apps/commit/128b995dd5d6fa31b7bff9d49b7c030abb21a232))
## [1.10.0] - 2026-12-19

### Bug Fixes

- *(autodroid)* Align OpenAPI service const, typed schemas, logs limit param, and CSRF 403 ([`05b5183`](https://github.com/wilsonborba/api_for_apps/commit/05b5183424bb3f9e717ebe1ec8f25e63028ef94f))

### Other Changes

- Merge pull request #87 from wilsonborba/feature/86-autodroid-openapi-gateway-fixes

fix(autodroid): align OpenAPI service const, typed schemas, logs limit param, and CSRF 403 ([`324fd2f`](https://github.com/wilsonborba/api_for_apps/commit/324fd2f740c882caa2e71887c46f68ee73677094))

### Miscellaneous Tasks

- *(gitflow)* Synchronize development with v1.9.0 ([`cc598c0`](https://github.com/wilsonborba/api_for_apps/commit/cc598c0c26cf76864bdb48aebfa0de4697dac77f))
- *(gitflow)* Synchronize feature line with v1.9.0 ([`da7442e`](https://github.com/wilsonborba/api_for_apps/commit/da7442e2c8dc6b854ac08c107f71cb1bf5a3db0b))
- *(gitflow)* Promote feature/main to development for v1.10.0 ([`0632e1c`](https://github.com/wilsonborba/api_for_apps/commit/0632e1c21c4230ba9cc4c0601d0631f4d4d01354))
- *(release)* Publish v1.10.0 ([`9718708`](https://github.com/wilsonborba/api_for_apps/commit/971870898ea215931b667e6f1e1e049d7db0c17d))
## [1.9.0] - 2026-12-19

### Features

- *(autodroid)* Register v2 gateway boundary, logs SSE, and OpenAPI docs ([`725c3ce`](https://github.com/wilsonborba/api_for_apps/commit/725c3ce667bc716cfa25953b42d3190bf6c2e29e))

### Other Changes

- Merge pull request #85 from wilsonborba/feature/84-autodroid-v2-gateway

feat(autodroid): register v2 gateway boundary, logs SSE, and OpenAPI docs ([`3dae20c`](https://github.com/wilsonborba/api_for_apps/commit/3dae20c9b9ef8657a0072a43b041180cf11b9cae))

### Miscellaneous Tasks

- *(gitflow)* Synchronize development with v1.8.0 ([`95c1e7f`](https://github.com/wilsonborba/api_for_apps/commit/95c1e7f4f25ffb5e1dc49703173e874ce5f4bccd))
- *(gitflow)* Synchronize feature line with v1.8.0 ([`c73f568`](https://github.com/wilsonborba/api_for_apps/commit/c73f5681b483bbf8586b70de57bb57ceb0922770))
- *(gitflow)* Promote feature/main to development for v1.9.0 ([`2cd1bc3`](https://github.com/wilsonborba/api_for_apps/commit/2cd1bc377971fbd168070d2a23e4e4143060921e))
- *(release)* Publish v1.9.0 ([`29ee563`](https://github.com/wilsonborba/api_for_apps/commit/29ee56355a28910e0a41d615a801cbba29838b3f))
## [1.8.0] - 2026-12-15

### Features

- *(downloads)* Serve verified fixed Apple and CLI release files ([`1a232f2`](https://github.com/wilsonborba/api_for_apps/commit/1a232f2825db0604587e1bfc99ad023fa944c9a8))

### Miscellaneous Tasks

- *(gitflow)* Synchronize development with v1.7.0 ([`5e871bc`](https://github.com/wilsonborba/api_for_apps/commit/5e871bc415853b2c8cbb71d49dfab27bb50cda1f))
- *(gitflow)* Synchronize feature line with v1.7.0 ([`0ff7e9a`](https://github.com/wilsonborba/api_for_apps/commit/0ff7e9a33ea12b583193d5f1bfcfd81e4e4a02ea))
- *(gitflow)* Integrate verified public release downloads ([`e23b87a`](https://github.com/wilsonborba/api_for_apps/commit/e23b87a01b62136e98c0441088f10f3e8e257102))
- *(gitflow)* Consolidate reviewed Apple changes ([`22b69b9`](https://github.com/wilsonborba/api_for_apps/commit/22b69b97c77662bb6815c8aa30973691bdc6b0bd))
- *(gitflow)* Integrate Apple support ([`9723c74`](https://github.com/wilsonborba/api_for_apps/commit/9723c74e9b26aef0c950c6f284f63743fb567171))
- *(gitflow)* Promote v1.8.0 ([`0cdaf44`](https://github.com/wilsonborba/api_for_apps/commit/0cdaf447bef3ecb03782b02aac3af9d567e8f687))
- *(release)* Publish v1.8.0 ([`f1ef5c3`](https://github.com/wilsonborba/api_for_apps/commit/f1ef5c30f151985c4ff29fe5205115c967bf06f8))
## [1.7.0] - 2026-12-15

### Features

- Bound Apple native authentication and public download routes ([`16adb35`](https://github.com/wilsonborba/api_for_apps/commit/16adb35edd7926486e3f6e0efcea01e0f3e0c9e9))
- Document verified Apple release channel boundaries ([`ec66976`](https://github.com/wilsonborba/api_for_apps/commit/ec66976e79e994a0ed64b5b15f3a5e3c1602cb95))
- Expose Cortex running version as read-only metadata ([`9838c4f`](https://github.com/wilsonborba/api_for_apps/commit/9838c4ff27b764059ee46a23b725032846e94fc4))

### Bug Fixes

- Compile telemetry test helpers only for tests ([`750b542`](https://github.com/wilsonborba/api_for_apps/commit/750b542b7dd3c53389dedf952014ad5e09a6af36))

### Miscellaneous Tasks

- *(gitflow)* Synchronize development with 1.6.5 ([`1fc3f85`](https://github.com/wilsonborba/api_for_apps/commit/1fc3f85882d29c6af7ba5ac1f30df26c5872c882))
- *(gitflow)* Synchronize feature line with 1.6.5 ([`1022fb8`](https://github.com/wilsonborba/api_for_apps/commit/1022fb8b3e6fae5240694acabbc2e7b4160d5b50))
- Prepare gateway 1.7.0 Apple channel release ([`02b62fc`](https://github.com/wilsonborba/api_for_apps/commit/02b62fc7f194abe174079f06f44b30d1bb3965c2))
- *(gitflow)* Consolidate reviewed Apple changes ([`168da10`](https://github.com/wilsonborba/api_for_apps/commit/168da109ed10ad8fa384c9f31130c8fec8a44abe))
- *(gitflow)* Integrate Apple support ([`7d86c68`](https://github.com/wilsonborba/api_for_apps/commit/7d86c689d8c308ef40626cc68ee3080ea09dc2c8))
- *(gitflow)* Promote v1.7.0 ([`e22635d`](https://github.com/wilsonborba/api_for_apps/commit/e22635d9f1a8e28098f05b4689e99de4a39a637f))
- *(release)* Publish v1.7.0 ([`a0de74f`](https://github.com/wilsonborba/api_for_apps/commit/a0de74f69c97300306c850597988cafc38d6b35e))
## [1.6.5] - 2026-12-13

### Bug Fixes

- *(auth)* Match csrf cookie expiry to session ttl and recover missing csrf on user info ([`3538af3`](https://github.com/wilsonborba/api_for_apps/commit/3538af3a126fb381ab3267b98c567003e554564b))

### Miscellaneous Tasks

- *(gitflow)* Synchronize development with 1.6.4 ([`2f290bb`](https://github.com/wilsonborba/api_for_apps/commit/2f290bb0edc21ccd51700bfa41f655621d720555))
- *(gitflow)* Synchronize feature line with 1.6.4 ([`62e1254`](https://github.com/wilsonborba/api_for_apps/commit/62e1254714ebcb02f7e155559bb3572cb401427f))
- *(gitflow)* Integrate csrf cookie session parity fix ([`b04600d`](https://github.com/wilsonborba/api_for_apps/commit/b04600df893343b207da8e6830f9de9585c3af4f))
- *(gitflow)* Promote csrf cookie session parity fix ([`f7af835`](https://github.com/wilsonborba/api_for_apps/commit/f7af835d0dfd833cdd2443911041fee9bac27b29))
- *(gitflow)* Promote gateway v1.6.5 ([`2143626`](https://github.com/wilsonborba/api_for_apps/commit/2143626f750f46bf25a2cbeeac607e27788a5281))
- *(release)* Gateway 1.6.5 ([`23dafe6`](https://github.com/wilsonborba/api_for_apps/commit/23dafe6546d7b1a7cb593203c574055f6dba597c))
## [1.6.4] - 2026-12-13

### Bug Fixes

- *(deploy)* Preserve committed OpenAPI contract and bound Cargo build jobs ([`508f41c`](https://github.com/wilsonborba/api_for_apps/commit/508f41c55f6fe35cec92588ad396e9034949071c))

### Refactor

- *(repo)* Remove tracked docs and relocate tools to scripts and tests ([`ce32029`](https://github.com/wilsonborba/api_for_apps/commit/ce3202983bc45937f0dfe389079610f5737db9d8))

### Miscellaneous Tasks

- *(gitflow)* Synchronize development with 1.6.3 ([`6a63b91`](https://github.com/wilsonborba/api_for_apps/commit/6a63b91039b8f86fc892af1d887ad618f85265d9))
- *(gitflow)* Synchronize feature line with 1.6.3 ([`1c913cb`](https://github.com/wilsonborba/api_for_apps/commit/1c913cb5b2043c37746f9fbf7f570647f5b70af4))
- *(gitflow)* Integrate docs and tools cleanup ([`7f40302`](https://github.com/wilsonborba/api_for_apps/commit/7f40302f34b6b01a1d1f686d272fd04455576c60))
- *(gitflow)* Promote docs and tools cleanup ([`455f62d`](https://github.com/wilsonborba/api_for_apps/commit/455f62d5f2d15cc7d3e0330a8ade0c7ab404aa7e))
- *(git)* Ignore local .cache directory ([`3aed6f1`](https://github.com/wilsonborba/api_for_apps/commit/3aed6f16c607f3985d2bb89a03a938b5ab7d275d))
- *(gitflow)* Integrate .cache gitignore rule ([`26004fb`](https://github.com/wilsonborba/api_for_apps/commit/26004fb1f91123909f519a9622bd4b22df4a2407))
- *(gitflow)* Promote .cache gitignore rule ([`8df936f`](https://github.com/wilsonborba/api_for_apps/commit/8df936f67a92018b28ec7c7566dfbb4f3368cc15))
- *(gitflow)* Integrate install_service release build fix ([`b29f3ca`](https://github.com/wilsonborba/api_for_apps/commit/b29f3ca732a022d0398aa493b275a2d10decf3d8))
- *(gitflow)* Promote install_service release build fix ([`2b4bb42`](https://github.com/wilsonborba/api_for_apps/commit/2b4bb428317620d1dc73adcc0a97cd49a2ef33e5))
- *(gitflow)* Promote gateway v1.6.4 ([`2b35635`](https://github.com/wilsonborba/api_for_apps/commit/2b356352a7ff14cdf6753adc98a32a9826ef6edd))
- *(release)* Gateway 1.6.4 ([`45f10f3`](https://github.com/wilsonborba/api_for_apps/commit/45f10f3608bb405a03c4dee5246c075084626ddc))
## [1.6.3] - 2026-12-12

### Other Changes

- Merge pull request #80 from wilsonborba/docs/67-certifications-lifecycle-220

docs(certifications): publish lifecycle and consent contracts ([`74afa38`](https://github.com/wilsonborba/api_for_apps/commit/74afa38164239b7cde9d1636c87aad97cf570a0e))
- Merge pull request #81 from wilsonborba/chore/67-lifecycle-docs-163

chore(release): prepare gateway v1.6.3 ([`097c710`](https://github.com/wilsonborba/api_for_apps/commit/097c7102ebe508aecb5debb8f59c50ccfa6af14d))

### Documentation

- *(certifications)* Describe draft lifecycle and explicit key consent ([`e57b0c9`](https://github.com/wilsonborba/api_for_apps/commit/e57b0c9a5ecce052f58d0a6ba92af82027e34c63))

### Miscellaneous Tasks

- *(gitflow)* Synchronize release line with v1.6.2 ([`1bb156f`](https://github.com/wilsonborba/api_for_apps/commit/1bb156f8016aacbe7a362259ee1c08927252c14b))
- *(gitflow)* Synchronize development with v1.6.2 ([`f840dbf`](https://github.com/wilsonborba/api_for_apps/commit/f840dbf0a2bd1528170e28d2c177ef0dbed63c32))
- *(gitflow)* Synchronize feature line with v1.6.2 ([`6ed70a7`](https://github.com/wilsonborba/api_for_apps/commit/6ed70a7220c782e6de9c8b905e522499ad136313))
- *(gitflow)* Promote reviewed gateway 1.6.3 ([`e1a8037`](https://github.com/wilsonborba/api_for_apps/commit/e1a803710f53df52c328315299a0c162b770d438))
- *(release)* Gateway 1.6.3 ([`df821bc`](https://github.com/wilsonborba/api_for_apps/commit/df821bcdf42258e467321771601114f206907308))
## [1.6.2] - 2026-12-12

### Documentation

- Document owner attempt certificate read and exact outcomes ([`0aaba39`](https://github.com/wilsonborba/api_for_apps/commit/0aaba39f5c204b81e5e8ae6d8190829d2af57b0e))

### Miscellaneous Tasks

- *(gitflow)* Synchronize gateway v1.6.1 into release/main ([`6edf1c9`](https://github.com/wilsonborba/api_for_apps/commit/6edf1c91758134888e074c888396ed1acb1fe439))
- *(gitflow)* Synchronize gateway v1.6.1 into development ([`9f46c6e`](https://github.com/wilsonborba/api_for_apps/commit/9f46c6e41ddfc2cdc2057aa9c5bc4b6be2788a7a))
- *(gitflow)* Synchronize gateway v1.6.1 into feature/main ([`7727486`](https://github.com/wilsonborba/api_for_apps/commit/77274865bd384dfb9691bef464de9c9032382f19))
- *(gitflow)* Integrate attempt certificate read contract ([`4f9e1fc`](https://github.com/wilsonborba/api_for_apps/commit/4f9e1fc8d268a64d576b9240f1b5b479b5c77a3a))
- *(gitflow)* Promote owner certificate API contract ([`4e1e56a`](https://github.com/wilsonborba/api_for_apps/commit/4e1e56affe2fd195f708439cebe9d879f4747add))
- *(release)* Promote gateway v1.6.2 to main ([`b25445d`](https://github.com/wilsonborba/api_for_apps/commit/b25445d19252eec926bdb7aba56ebcbdf776548c))
## [1.6.1] - 2026-12-12

### Bug Fixes

- *(docs)* Expose owner earned certificate collection contract (#67) ([`24698b3`](https://github.com/wilsonborba/api_for_apps/commit/24698b3728edf06cc79054a3521955b2cb55b27f))

### Miscellaneous Tasks

- *(gitflow)* Synchronize gateway v1.6.0 into release/main ([`0f148fb`](https://github.com/wilsonborba/api_for_apps/commit/0f148fbf6e445618850dd5d902597103b5153926))
- *(gitflow)* Synchronize gateway v1.6.0 into development ([`6655e95`](https://github.com/wilsonborba/api_for_apps/commit/6655e958c079f72e2aa9362f4f1eddfb50ecacec))
- *(gitflow)* Synchronize gateway v1.6.0 into feature/main ([`134245c`](https://github.com/wilsonborba/api_for_apps/commit/134245c124e695961920eb39cd6de8c3f1d4714b))
- *(gitflow)* Integrate reviewed Certifications certificate collection contract ([`e213a4a`](https://github.com/wilsonborba/api_for_apps/commit/e213a4a4b40d4b7afd97abb63df497845c087545))
- *(gitflow)* Promote Certifications collection contract ([`b69ab27`](https://github.com/wilsonborba/api_for_apps/commit/b69ab279aee5bca2c39b0813564f5cfb2ae5d5f4))
- *(release)* Promote gateway v1.6.1 to main ([`ef6dacb`](https://github.com/wilsonborba/api_for_apps/commit/ef6dacb004b44591d98c6a4c7fbf492ec1d646c3))
## [1.6.0] - 2026-12-12

### Features

- *(certifications)* Register native clients and public app downloads ([`0b2886d`](https://github.com/wilsonborba/api_for_apps/commit/0b2886dbf53dad4f8103cf9389606f0c1f13befd))
- *(reports)* Proxy render jobs through verified user sessions ([`5de2786`](https://github.com/wilsonborba/api_for_apps/commit/5de2786daa92d38f4b1b5e1a20380a918468ae6f))

### Bug Fixes

- *(reports)* Reject ambiguous render job proxy paths ([`40c8c7e`](https://github.com/wilsonborba/api_for_apps/commit/40c8c7ebfb26af7f207c7f1fcdc228080bf2462f))

### Refactor

- *(proxy)* Simplify the protected-header filter ([`dbfe9dd`](https://github.com/wilsonborba/api_for_apps/commit/dbfe9dda67365093a037778467b1b240784e6b56))

### Documentation

- *(reports)* Bind the final user-render contract source ([`9c2a1d2`](https://github.com/wilsonborba/api_for_apps/commit/9c2a1d2000f36c0de6b9b8233379a5e204eaf069))

### Miscellaneous Tasks

- *(gitflow)* Back-merge v1.5.7 into development ([`89aaea4`](https://github.com/wilsonborba/api_for_apps/commit/89aaea4a630f82908047ab229a3b8ba704ad53ef))
- *(gitflow)* Back-merge v1.5.7 into feature/main ([`1b4a356`](https://github.com/wilsonborba/api_for_apps/commit/1b4a356e6f5b165c5f2512cbf9260d50cec7a388))
- *(changelog)* Record the final proxy safeguards ([`8d50efa`](https://github.com/wilsonborba/api_for_apps/commit/8d50efa752ab3a6a0eef6791d1953237a515558b))
- *(gitflow)* Integrate Certifications delivery and owner-scoped Reports (#78) ([`ade5b80`](https://github.com/wilsonborba/api_for_apps/commit/ade5b803b01481e93b454202885f156460bc7048))
- *(gitflow)* Promote reviewed gateway routes into development ([`43a71de`](https://github.com/wilsonborba/api_for_apps/commit/43a71de70255f0832eb267fe1e78fde8a40be60a))
- *(release)* Promote gateway v1.6.0 to main ([`8da2fa1`](https://github.com/wilsonborba/api_for_apps/commit/8da2fa18279fabebe4b56ef2abb3b1b609f9ec33))
## [1.5.7] - 2026-12-12

### Bug Fixes

- *(annotations)* Apply 3000s upstream timeout to Annotations SSE streams ([`0081d72`](https://github.com/wilsonborba/api_for_apps/commit/0081d72f4aa2362e60778e8de23f424807d5c752))

### Other Changes

- Merge branch 'fix/annotations-sse-timeout' into feature/main ([`863d455`](https://github.com/wilsonborba/api_for_apps/commit/863d4556d8e8184c657e4f59110bdb70e362859c))
- Promote Gateway v1.5.7 ([`cc8fae6`](https://github.com/wilsonborba/api_for_apps/commit/cc8fae65782dc76e996988f65e0827b9bdc4df70))
- Merge branch 'release/v1.5.7' into main ([`a8d7b67`](https://github.com/wilsonborba/api_for_apps/commit/a8d7b67052b4a9ea99db2a171adebd4234e10077))

### Miscellaneous Tasks

- *(gitflow)* Back-merge v1.5.6 into development ([`80ca659`](https://github.com/wilsonborba/api_for_apps/commit/80ca659315d4fa66a34a975e324c09822c38c320))
## [1.5.6] - 2026-12-10

### Other Changes

- Expose conservative telemetry retry timing to allowed browsers ([`4403c32`](https://github.com/wilsonborba/api_for_apps/commit/4403c32531617d072ce643fbe00aa726acff1a7a))
- Integrate Gateway v1.5.6 ([`7a9f1df`](https://github.com/wilsonborba/api_for_apps/commit/7a9f1dfa4df359d3ba8587259c9423948551fc8b))
- Promote Gateway v1.5.6 ([`78e59b1`](https://github.com/wilsonborba/api_for_apps/commit/78e59b1a1b54240f2cf2ede2b037aa0b98ee62c6))

### Miscellaneous Tasks

- *(gitflow)* Back-merge v1.5.5 into development ([`d71970e`](https://github.com/wilsonborba/api_for_apps/commit/d71970ec651fd201a011c2c819a2b1d951387ee3))
## [1.5.5] - 2026-12-10

### Other Changes

- Hide unverified internal connector addresses from visitor history ([`d82ef56`](https://github.com/wilsonborba/api_for_apps/commit/d82ef56a69ed8a18fb90a722eb30d03031bc6075))
- Integrate Gateway v1.5.5 ([`ffe93c3`](https://github.com/wilsonborba/api_for_apps/commit/ffe93c3c83df58f74366bdd3d0267c2e4d58b003))
- Promote Gateway v1.5.5 ([`f3343f3`](https://github.com/wilsonborba/api_for_apps/commit/f3343f3d3f6d18ffe2aa12cb4340342c1cd996dc))

### Miscellaneous Tasks

- *(gitflow)* Back-merge v1.5.4 into development ([`7122baf`](https://github.com/wilsonborba/api_for_apps/commit/7122bafdec5bb7c5b6c210731725d4f527e4a7d8))
## [1.5.4] - 2026-12-10

### Bug Fixes

- *(release)* Align embedded gateway version and private visit receipt ([`474c9c9`](https://github.com/wilsonborba/api_for_apps/commit/474c9c9c9708c62de24fb0a96059327dfdd60f5f))

### Other Changes

- Integrate Gateway v1.5.4 ([`f3ba54f`](https://github.com/wilsonborba/api_for_apps/commit/f3ba54fb08a365df5f93b882e3d981752b689734))
- Promote Gateway v1.5.4 ([`10fe508`](https://github.com/wilsonborba/api_for_apps/commit/10fe508a965c88fe8c0c21de3957c140023a64a3))

### Miscellaneous Tasks

- *(gitflow)* Back-merge v1.5.3 into development ([`79ede43`](https://github.com/wilsonborba/api_for_apps/commit/79ede43dc0622eaae136b32d28e29fd8e1449477))
## [1.5.3] - 2026-12-10

### Bug Fixes

- *(instant)* Bind fresh collected views to private room generation ([`d6f0c80`](https://github.com/wilsonborba/api_for_apps/commit/d6f0c807267ede54d7ab433678bae17a2717c7ac))

### Other Changes

- Integrate Gateway v1.5.3 ([`dca1bfd`](https://github.com/wilsonborba/api_for_apps/commit/dca1bfd25d8b4ba094c0d90a3af771f99557f316))
- Promote Gateway v1.5.3 ([`03aa2ed`](https://github.com/wilsonborba/api_for_apps/commit/03aa2edce516c0bfd26bc2465facb94327e2aace))

### Miscellaneous Tasks

- *(gitflow)* Back-merge v1.5.2 into development ([`43d5f13`](https://github.com/wilsonborba/api_for_apps/commit/43d5f13ca6773a1db53db3c4096f1f989ca2d0fe))
## [1.5.2] - 2026-12-10

### Features

- *(annotations)* Read existing Instant visitors for verified room creator ([`8c5d330`](https://github.com/wilsonborba/api_for_apps/commit/8c5d3303fd3026d9e64cc3fe057106f3b5e33ee6))

### Other Changes

- Sync the remote 1.4.9 synchronize commit into development ([`99bc418`](https://github.com/wilsonborba/api_for_apps/commit/99bc418760f41f23b9dbf3bd0adcc59e081cedd0))
- Sync the remote 1.4.9 synchronize commit into feature/main ([`668847f`](https://github.com/wilsonborba/api_for_apps/commit/668847f6dbaf22de4ef840e7f9f290e35df3acf6))
- Integrate Gateway v1.5.2 ([`e694bb0`](https://github.com/wilsonborba/api_for_apps/commit/e694bb08b8507fd5f3a93fa60cebc59a2d30e445))
- Promote Gateway v1.5.2 ([`ebe5490`](https://github.com/wilsonborba/api_for_apps/commit/ebe5490e31f127c2a876788ec50c0d3cbf03b1cc))

### Miscellaneous Tasks

- *(gitflow)* Back-merge v1.5.1 into development ([`a4e1a57`](https://github.com/wilsonborba/api_for_apps/commit/a4e1a5764160364a27c8e61e0b20158ae913b0d8))
- *(release)* Synchronize api_for_apps 1.4.9 ([`69faba8`](https://github.com/wilsonborba/api_for_apps/commit/69faba819f850d9dc2b07e560d20362689d11d25))
- *(release)* Synchronize api_for_apps 1.4.9 ([`b9b8931`](https://github.com/wilsonborba/api_for_apps/commit/b9b8931251a2abea0c4609306c17d0d1df8c7442))
## [1.5.1] - 2026-12-09

### Bug Fixes

- *(auth)* Accept app_id in the OAuth start contract check (#77) ([`8888fc6`](https://github.com/wilsonborba/api_for_apps/commit/8888fc695016db6d2bb0d8b046af11eb00e33c90))

### Other Changes

- Bring the OAuth start app_id fix into development (#77) ([`9633c65`](https://github.com/wilsonborba/api_for_apps/commit/9633c65606d7afac5808f6dd43e816c5e9c9be23))
- Release v1.5.1 into main ([`19f0205`](https://github.com/wilsonborba/api_for_apps/commit/19f0205046eb5c47020a8febcabd17001a7d4259))

### Miscellaneous Tasks

- *(gitflow)* Back-merge v1.5.0 into development ([`3e0b486`](https://github.com/wilsonborba/api_for_apps/commit/3e0b486ed5c24329223090a6e4629dce7c718dea))
- *(release)* V1.5.1 ([`0354067`](https://github.com/wilsonborba/api_for_apps/commit/03540670395f0d98a04e593a0df36d7c1d05e57e))
## [1.5.0] - 2026-12-09

### Bug Fixes

- *(auth)* Read the application as app_id (#76) ([`ba297d7`](https://github.com/wilsonborba/api_for_apps/commit/ba297d72608e57af27e4402b5ce65ab22ff0e4e4))

### Other Changes

- Bring the app_id request field into development (#76) ([`0d532f9`](https://github.com/wilsonborba/api_for_apps/commit/0d532f90781222cf2870e462f9a30790ad9cc8b7))
- Release v1.5.0 into main ([`eecbb39`](https://github.com/wilsonborba/api_for_apps/commit/eecbb391e86fee229e2fec693f640248032cd858))

### Miscellaneous Tasks

- *(release)* V1.5.0 ([`0576410`](https://github.com/wilsonborba/api_for_apps/commit/0576410aa07466bc6a5bc8cd93e7a94a1f749426))
## [1.4.9] - 2026-12-06

### Features

- *(cortex)* Add admin proxy protection for Cortex admin routes ([`71b7cfc`](https://github.com/wilsonborba/api_for_apps/commit/71b7cfcd7fba1b89fcdfa7af2a65f9b039c18f7b))

### Miscellaneous Tasks

- *(release)* Synchronize api_for_apps 1.4.8 release ([`eddee5d`](https://github.com/wilsonborba/api_for_apps/commit/eddee5de8969aeebfd2c24a840b470a76c9a61bb))
- *(release)* Synchronize api_for_apps 1.4.8 release ([`affd079`](https://github.com/wilsonborba/api_for_apps/commit/affd079b327c3381f06c540f765546047394db41))
- *(release)* Synchronize api_for_apps 1.4.8 release ([`d067dc5`](https://github.com/wilsonborba/api_for_apps/commit/d067dc56de7b4c7e218e90f886f8f0cf0be15cfd))
- *(release)* Promote api_for_apps 1.4.9 to feature/main ([`c5f8abc`](https://github.com/wilsonborba/api_for_apps/commit/c5f8abcad231f8838ebed53e826958e88e3ccea0))
- *(release)* Promote api_for_apps 1.4.9 to development ([`87fe2af`](https://github.com/wilsonborba/api_for_apps/commit/87fe2af8a473e9a95f2c7f11ac7ec43210d841a4))
- *(release)* Promote api_for_apps 1.4.9 to release/main ([`1e9b83f`](https://github.com/wilsonborba/api_for_apps/commit/1e9b83f12d582396dcf64eab51b9e63d08336974))
- *(release)* Promote api_for_apps 1.4.9 to main ([`f8d20c3`](https://github.com/wilsonborba/api_for_apps/commit/f8d20c35d35a043ec23d536b2315e2ab1c776fa4))
## [1.4.8] - 2026-12-06

### Bug Fixes

- *(support)* Isolate FSM attachments by application ([`b8f86a7`](https://github.com/wilsonborba/api_for_apps/commit/b8f86a7020069e85965ab1267e54d22f3bbc44ac))

### Miscellaneous Tasks

- *(release)* Synchronize api_for_apps 1.4.7 release ([`2879729`](https://github.com/wilsonborba/api_for_apps/commit/2879729fa999b0e9d59357ef5fd2e61b2f3ebbc2))
- *(release)* Synchronize api_for_apps 1.4.7 release ([`e682dd1`](https://github.com/wilsonborba/api_for_apps/commit/e682dd1967d9ec0630adc48cc630b9f6d24b205d))
- *(release)* Integrate Support namespace for 1.4.8 on feature/main ([`62b8ae3`](https://github.com/wilsonborba/api_for_apps/commit/62b8ae358187836d04a44ac929b758f6787f7cbb))
- *(release)* Integrate Support namespace for 1.4.8 on development ([`78f5141`](https://github.com/wilsonborba/api_for_apps/commit/78f514132b1b42f36c3875c90b69c0b5e9cdbc9f))
- *(release)* Integrate Support namespace for 1.4.8 on release/main ([`4c8da50`](https://github.com/wilsonborba/api_for_apps/commit/4c8da509b0dfacac46500fff3b076f2349ec12e6))
- *(release)* Integrate Support namespace for 1.4.8 on main ([`90e76bf`](https://github.com/wilsonborba/api_for_apps/commit/90e76bfad1a24827689c3cd13b1d995e0c7cd9e4))
## [1.4.7] - 2026-12-05

### Bug Fixes

- *(release)* Integrate api_for_apps 1.4.7 ([`329299e`](https://github.com/wilsonborba/api_for_apps/commit/329299e2b4f7dc2ddec768f50a81d21042286781))

### Documentation

- Publish Cortex remote transcript contract ([`21f74ce`](https://github.com/wilsonborba/api_for_apps/commit/21f74cec906545e52c7791cde06e4288ca25ede4))

### Miscellaneous Tasks

- *(release)* Synchronize api_for_apps 1.4.6 release ([`ec84fbb`](https://github.com/wilsonborba/api_for_apps/commit/ec84fbb0efa98cbae1e8c2ba3b1da3dd6e921a32))
- *(release)* Synchronize api_for_apps 1.4.6 release ([`58675fe`](https://github.com/wilsonborba/api_for_apps/commit/58675febdb05a282a7c6a352632989dcff643014))
- *(release)* Validate api_for_apps 1.4.7 ([`4fffe16`](https://github.com/wilsonborba/api_for_apps/commit/4fffe160bac598d3f60ddfe447b3bfe416347f81))
- *(release)* Stage api_for_apps 1.4.7 ([`c5b41e4`](https://github.com/wilsonborba/api_for_apps/commit/c5b41e4e92012be997f48fed6d174fa26dfcb2d9))
- *(release)* Release api_for_apps v1.4.7 ([`19432ff`](https://github.com/wilsonborba/api_for_apps/commit/19432ffe611aaf764c12e5518f59c911de5fe556))
## [1.4.6] - 2026-12-05

### Bug Fixes

- *(release)* Integrate api_for_apps 1.4.6 ([`c672ca4`](https://github.com/wilsonborba/api_for_apps/commit/c672ca42697c0c5b30f8cb34bdeab6b52836d888))

### Documentation

- *(cortex)* Document CLI chat origin ([`51bc60b`](https://github.com/wilsonborba/api_for_apps/commit/51bc60b2ae3e68b329e089180c68dc8b1b9e0f21))
- *(cortex)* Publish enum defaults ([`52d7e7b`](https://github.com/wilsonborba/api_for_apps/commit/52d7e7b33e70d1b841354de19c439fabdae78997))
- *(release)* Record gateway 1.4.6 notes ([`e085968`](https://github.com/wilsonborba/api_for_apps/commit/e085968a68b1d5405b46b176796f016ce6047645))
- *(cortex)* Clarify omitted history origin ([`50d5c75`](https://github.com/wilsonborba/api_for_apps/commit/50d5c7511965884599fc0c6ef6e0b95ba1645065))
- *(release)* Refresh 1.4.6 notes ([`d17fd0c`](https://github.com/wilsonborba/api_for_apps/commit/d17fd0cca5c16acc1ebe17d94cfd43fa9c3c95b7))

### Miscellaneous Tasks

- *(release)* Synchronize api_for_apps 1.4.5 release ([`a129d77`](https://github.com/wilsonborba/api_for_apps/commit/a129d7746f2b2697a0b6d6a66543249a9076a8ac))
- *(release)* Synchronize api_for_apps 1.4.5 release ([`476a07f`](https://github.com/wilsonborba/api_for_apps/commit/476a07f54e9a0b595949a8e979178b3e88dab410))
- *(release)* Validate api_for_apps 1.4.6 ([`0af8f64`](https://github.com/wilsonborba/api_for_apps/commit/0af8f64fef5531f91ddf3f52bc125a94a95edcd5))
- *(release)* Stage api_for_apps 1.4.6 ([`42e47b0`](https://github.com/wilsonborba/api_for_apps/commit/42e47b01d2549c2d0eb31426e6e863ce8c8bbe94))
- *(release)* Release api_for_apps v1.4.6 ([`631fe3f`](https://github.com/wilsonborba/api_for_apps/commit/631fe3f5be5741c12f7740f38333c7ad496c7b0b))
## [1.4.5] - 2026-12-05

### Bug Fixes

- *(release)* Integrate api_for_apps 1.4.5 ([`293f3dd`](https://github.com/wilsonborba/api_for_apps/commit/293f3ddb77512cfd8eead203acd312430dd796bc))

### Documentation

- *(cortex)* Describe voice and remote CLI payloads ([`c7667a0`](https://github.com/wilsonborba/api_for_apps/commit/c7667a0ad3ffa500e601c54dd3ab15e2cd4fb9a5))
- *(cortex)* Preserve remote event payload contracts ([`d54f4a8`](https://github.com/wilsonborba/api_for_apps/commit/d54f4a81c57e59c0c096afbeadb33db4cdf5b40a))
- *(release)* Update gateway OpenAPI version ([`e14da2c`](https://github.com/wilsonborba/api_for_apps/commit/e14da2cd2d50a2f7106f78d32fd4bf3970a9cba4))

### Miscellaneous Tasks

- *(release)* Synchronize gateway 1.4.4 release ([`1700752`](https://github.com/wilsonborba/api_for_apps/commit/1700752ef8619efe772bdfda610cdce275b5b6c7))
- *(release)* Synchronize gateway 1.4.4 release ([`8f47aac`](https://github.com/wilsonborba/api_for_apps/commit/8f47aac6e99e1d58c4bccf1ec7f11332f3b6c8cc))
- *(release)* Validate api_for_apps 1.4.5 ([`6330148`](https://github.com/wilsonborba/api_for_apps/commit/633014825afa5b212f3051500915a1db0708b4e9))
- *(release)* Stage api_for_apps 1.4.5 ([`38c674c`](https://github.com/wilsonborba/api_for_apps/commit/38c674c889b18afaadcf0540d38146a86fd1a2a8))
- *(release)* Release api_for_apps v1.4.5 ([`a04be53`](https://github.com/wilsonborba/api_for_apps/commit/a04be530a55890ba6c67cd3dba82e91733809b21))
## [1.4.4] - 2026-12-05

### Bug Fixes

- *(auth)* Preserve OAuth state through Supabase PKCE redirects ([`733edbc`](https://github.com/wilsonborba/api_for_apps/commit/733edbceb8498fcae8b6f298af7ecb189ac94a8c))
- *(docs)* Synchronize packaged OAuth callback contract and gateway version ([`59eecb1`](https://github.com/wilsonborba/api_for_apps/commit/59eecb15f502e5cc5fe24fdd7edb59e8987797ce))
- *(auth)* Integrate Google OAuth callback state recovery ([`6966065`](https://github.com/wilsonborba/api_for_apps/commit/69660654100e65b7e90da189fe48cf3bd70991a2))
- *(auth)* Validate gateway 1.4.4 OAuth callback recovery ([`709015f`](https://github.com/wilsonborba/api_for_apps/commit/709015fd54e9ef4dc114c002da7bae3f0931d293))

### Miscellaneous Tasks

- *(release)* Synchronize gateway 1.4.3 release ([`d056ef3`](https://github.com/wilsonborba/api_for_apps/commit/d056ef392dd73abda2a8a48a619984ee9cc3dbd5))
- *(release)* Synchronize gateway 1.4.3 release ([`4e3b27a`](https://github.com/wilsonborba/api_for_apps/commit/4e3b27ada6386fe97cc072658c8511fbefa56447))
- *(release)* Finalize gateway 1.4.4 release notes ([`2ba3fc6`](https://github.com/wilsonborba/api_for_apps/commit/2ba3fc667065527ade58b03371f1967feb3e6ed0))
- *(release)* Integrate gateway 1.4.4 stable release ([`dd791c3`](https://github.com/wilsonborba/api_for_apps/commit/dd791c365094049225ea62704adf9de76a220be8))
- *(release)* Release gateway v1.4.4 ([`cb4dc0a`](https://github.com/wilsonborba/api_for_apps/commit/cb4dc0a61e93dbd3324084cdaf4374e38cdc25e2))
## [1.4.3] - 2026-12-05

### Bug Fixes

- *(docs)* Refresh reports producer source inventory ([`b732f54`](https://github.com/wilsonborba/api_for_apps/commit/b732f541887a4f14cf14c9256a84b040a2bcb9ce))
- *(runtime)* Exclude gateway-owned ops from producer inventory ([`79a76cc`](https://github.com/wilsonborba/api_for_apps/commit/79a76cc4ee8ebe0240d9d0042e610138df61f2cf))
- *(docs)* Integrate verified Reports 3.2 producer inventory ([`4350418`](https://github.com/wilsonborba/api_for_apps/commit/4350418c78e0a6e6816370a48baae3082c9b3f4c))
- *(docs)* Integrate gateway 1.4.3 ([`2d839ee`](https://github.com/wilsonborba/api_for_apps/commit/2d839eed6d810b734a52b65f52b5778298440afc))

### Miscellaneous Tasks

- *(release)* Synchronize gateway 1.4.2 release ([`4a7d24a`](https://github.com/wilsonborba/api_for_apps/commit/4a7d24a303d703667ad948aac32f8655ff868e90))
- *(release)* Release gateway v1.4.3 ([`975f570`](https://github.com/wilsonborba/api_for_apps/commit/975f570617f287e40e2d39932babef197a5ca7b6))
## [1.4.2] - 2026-12-05

### Bug Fixes

- *(docs)* Avoid null routes from unmatched runtime overrides ([`862cfdd`](https://github.com/wilsonborba/api_for_apps/commit/862cfdd021ab8a74cec51bfdb5ad2d824d0d577e))
- *(docs)* Integrate safe runtime overrides for gateway 1.4.2 ([`fd2261c`](https://github.com/wilsonborba/api_for_apps/commit/fd2261c03f4b67b15f0bbb4b91a65054cf96b0ed))

### Documentation

- *(changelog)* Record gateway 1.4.2 correction ([`8660ee8`](https://github.com/wilsonborba/api_for_apps/commit/8660ee8bfbf43ad17b0fbf5f05fee825557aad74))

### Miscellaneous Tasks

- *(release)* Synchronize gateway 1.4.1 release metadata ([`cf4c67c`](https://github.com/wilsonborba/api_for_apps/commit/cf4c67c328b53b9184693a73a692275095a14bcc))
- *(release)* Integrate gateway 1.4.2 ([`157410d`](https://github.com/wilsonborba/api_for_apps/commit/157410d34e8d1326b5cd9f25f58f63a0b8df0ee4))
- *(release)* Release gateway v1.4.2 ([`41131b9`](https://github.com/wilsonborba/api_for_apps/commit/41131b9c3ee9565dd71d82d7f389d37a181120a3))
## [1.4.1] - 2026-12-05

### Bug Fixes

- *(runtime)* Preserve verified source inventory ([`d78011c`](https://github.com/wilsonborba/api_for_apps/commit/d78011c5d78fed3a6d753dc26b2137af2690f5a6))
- *(docs)* Preserve verified source inventories for gateway 1.4.1 ([`5c36242`](https://github.com/wilsonborba/api_for_apps/commit/5c36242134763050a5b30981e3fd5043a9788715))

### Documentation

- *(changelog)* Generate gateway 1.4.1 release notes ([`6b17a4c`](https://github.com/wilsonborba/api_for_apps/commit/6b17a4c35600b5ad02b456fbfadca4b34f90853c))

### Miscellaneous Tasks

- *(release)* Synchronize gateway 1.4.0 release ([`940f37a`](https://github.com/wilsonborba/api_for_apps/commit/940f37ab1efdb8344b7314352c788896b993c4d6))
- *(release)* Integrate gateway 1.4.1 ([`dcbfa47`](https://github.com/wilsonborba/api_for_apps/commit/dcbfa47e2b57c7ac7aa3a599cd142827a7052e0d))
- *(release)* Release gateway v1.4.1 ([`f9e3a79`](https://github.com/wilsonborba/api_for_apps/commit/f9e3a79009a37f4eab2cbfb21315b11d30c59b2d))
## [1.4.0] - 2026-12-05

### Features

- *(db)* Add the app catalog schema foundation (#57) ([`c129656`](https://github.com/wilsonborba/api_for_apps/commit/c129656f50801db19d43f3980ca5414f62e42bc0))
- *(db)* Merge app catalog foundation (#57) ([`b9560dc`](https://github.com/wilsonborba/api_for_apps/commit/b9560dcb9db07dc8a0d17c46d6c7aa6885a21322))
- *(logs)* Add admin streams and bounded app recording (#58) ([`fbbf1a7`](https://github.com/wilsonborba/api_for_apps/commit/fbbf1a7bf238a4e2a04cf062d7e5e9149548c119))
- *(logs)* Merge protected streams and recording (#58) ([`6e4caa8`](https://github.com/wilsonborba/api_for_apps/commit/6e4caa80a5b35e38aa0211ce621904bc8dbafef0))
- *(telemetry)* Store frontend errors and usage in relational appdb tables ([`ee9c83f`](https://github.com/wilsonborba/api_for_apps/commit/ee9c83fd00f3c0a211c985ced490e88c7db12769))
- *(auth)* Add the installed-app login handoff (#64) ([`8427491`](https://github.com/wilsonborba/api_for_apps/commit/84274919fd8e62977c2f6a5cb995f351d9dbba24))
- *(auth)* Add purpose-bound browser continuation (#65) ([`c41b867`](https://github.com/wilsonborba/api_for_apps/commit/c41b8673a3dcf67a0f6a64f6b8efe6ed7d005a51))
- *(plans)* Add normalized central Free plan catalog (#66) ([`fdc0b82`](https://github.com/wilsonborba/api_for_apps/commit/fdc0b8259b6a240b609c967089dee13849c48d00))
- *(waitlist)* Add central waitlist and FK-backed support tickets (#57) ([`16b6e93`](https://github.com/wilsonborba/api_for_apps/commit/16b6e93ef74aecb7f23c1e4f21a6cebba3355599))
- *(identity)* Forward trusted account display names (#71) ([`457fd00`](https://github.com/wilsonborba/api_for_apps/commit/457fd0046c2dedbac6e7cee82f053f09df1c3e6e))
- *(annotations)* Expose v2 Annotations gateway routes and update central docs (#73) ([`8a08408`](https://github.com/wilsonborba/api_for_apps/commit/8a0840805e572b33f85ad631b5558dae86546a34))
- *(auth)* Register Annotations browser origin for session exchange (#74) ([`6883de0`](https://github.com/wilsonborba/api_for_apps/commit/6883de0697e53ee3cf9a3bb8bfe121d49f2bcb5d))
- *(proxy)* Allow app release downloads for annotations ([`a3cfe5a`](https://github.com/wilsonborba/api_for_apps/commit/a3cfe5afd71e6424658f09b74f6ff5cfe0aa41cf))

### Bug Fixes

- *(logs)* Enforce the saved log read retention window (#58) ([`34c7eda`](https://github.com/wilsonborba/api_for_apps/commit/34c7edafabf561f176306d400e681110f458143a))
- *(logs)* Redact service keys and specify saved log responses (#58) ([`7c3d54a`](https://github.com/wilsonborba/api_for_apps/commit/7c3d54a9eabc3fcf80bfbc24675a89a5bf1611f6))
- *(logs)* Merge complete secret filtering and response contracts (#58) ([`2d1cf9e`](https://github.com/wilsonborba/api_for_apps/commit/2d1cf9e3902178634c6b2e1b8475213cfe135183))
- *(v2)* Read Cortex v2 logs through SSE (#61) ([`c63aea1`](https://github.com/wilsonborba/api_for_apps/commit/c63aea1f12aa6188ab83d43e1eb338039f2e6dda))
- *(v2)* Discover-cortex-rust-contracts (#62) ([`a37fe5f`](https://github.com/wilsonborba/api_for_apps/commit/a37fe5f9b4ea1c81f8abf99515db4bffce2c89e4))
- *(v2)* Refresh-final-contract-source-hashes (#62) ([`ce75898`](https://github.com/wilsonborba/api_for_apps/commit/ce7589854057056aa8ed4c0b02789d871319df4f))
- *(auth)* Report network refusal and test the Valkey swap path (#64) ([`4dace95`](https://github.com/wilsonborba/api_for_apps/commit/4dace95143ac83fac82d280b0067c8d2f0c556b5))
- *(support)* Add the ticket user foreign key to the support constraints (#57) ([`2f1fdd6`](https://github.com/wilsonborba/api_for_apps/commit/2f1fdd6218113fb796b9d8ddc1eeb2750f3a3f19))
- *(auth)* Key the rate limiter by the trusted client IP (#69) ([`1e30ce3`](https://github.com/wilsonborba/api_for_apps/commit/1e30ce3a53f65cce7baf800244c3322a11b171f1))
- *(auth)* Add trusted login location and handoff cancellation (#64) ([`eb62329`](https://github.com/wilsonborba/api_for_apps/commit/eb62329f17597088ef82699d043b1196f8809821))
- *(proxy)* Strip client permission identity headers (#72) ([`4ff6a05`](https://github.com/wilsonborba/api_for_apps/commit/4ff6a0588f204638919a76b9b72ebfe1bfbc1433))
- *(db)* Enforce ticket constraints without legacy cleanup (#68) ([`a62b1de`](https://github.com/wilsonborba/api_for_apps/commit/a62b1de33493a3faf3184a9b763cbd79f9037e70))
- *(exchange)* Remove personal network origins from public annotations defaults (#74) ([`76af974`](https://github.com/wilsonborba/api_for_apps/commit/76af974346624ac53978339e127aefd9274d5375))
- *(docs)* Reconcile central gateway contracts, access boundaries, and Cortex/Reports docs (#67) ([`a790096`](https://github.com/wilsonborba/api_for_apps/commit/a79009647f8507f496230a0aa170d152832c9445))
- *(docs#67)* Discover rust certifications routes and update registry to sse ([`73bad5a`](https://github.com/wilsonborba/api_for_apps/commit/73bad5ab702bd1b2110e575049df0c0733f78515))
- *(docs#67)* Make default workspace resolve canonical directory when run from cache worktree ([`7313c7a`](https://github.com/wilsonborba/api_for_apps/commit/7313c7ab64893a0faf71ca259465b935ec7de3d4))
- *(docs#67)* Align prepared study route response DTO with StudyDetail ([`5b63177`](https://github.com/wilsonborba/api_for_apps/commit/5b6317774605defc3dd528c5b282b22730d46ba3))
- *(docs)* Portable workspace discovery and certifications 43 contracts ([`0654e36`](https://github.com/wilsonborba/api_for_apps/commit/0654e360b12424596bc597946a2bc5f3f56cc68e))
- *(docs#67)* Discover owner quiz summary and complete attempt history filters ([`17daa36`](https://github.com/wilsonborba/api_for_apps/commit/17daa3693fd11db0da0fdfd92e209a11024aba43))
- *(docs#67)* Resolve dangling local schema references and enforce whole-document integrity ([`8af7f3c`](https://github.com/wilsonborba/api_for_apps/commit/8af7f3c5a819f906ef5647cf074e313af51685b9))
- *(docs#67)* Map annotations instant items to discovered ItemWrite schema ([`fd478dc`](https://github.com/wilsonborba/api_for_apps/commit/fd478dc22ef38c93f91de6c28f4be6b2bfa37bdd))
- *(docs#67)* Map annotations prepared certification route to discovered DTOs ([`6ebbd75`](https://github.com/wilsonborba/api_for_apps/commit/6ebbd75b07caa894e7c607af161fd057cc52cff5))
- *(docs#67)* Freeze committed openapi artifact with prepared certification route ([`94b1603`](https://github.com/wilsonborba/api_for_apps/commit/94b160343294db659e8753f20830f2f059dbffcf))
- *(docs#67)* Document certifications visual jobs, upload, png stream, and deprecate legacy visual ([`a33bde4`](https://github.com/wilsonborba/api_for_apps/commit/a33bde4ce84fe509a60d9ed827f3d0d734c9842d))
- *(docs#67)* Bind accepted notes snapshot 7e97d15 and hash 9db4bdb7 ([`8565ee2`](https://github.com/wilsonborba/api_for_apps/commit/8565ee273a49ca173f78cb930a2bc8eb6e503ac8))
- *(docs#67)* Document visual admission error responses and remove legacy requestBody ([`03ed2ce`](https://github.com/wilsonborba/api_for_apps/commit/03ed2ced8a84e73323b32017e5ec311f15d571b3))
- *(docs)* Clarify visual upload 400 insertion failure semantics ([`465f50b`](https://github.com/wilsonborba/api_for_apps/commit/465f50b9af8ed7abd7f10f113e2b1e73cf028c09))
- *(docs#67)* Match dual JSON and multipart sources request formats ([`3015ba8`](https://github.com/wilsonborba/api_for_apps/commit/3015ba8fb5fec5acd2b0a99b55da77041f64302d))
- *(docs#67)* Regenerate openapi spec with accurate UploadSourceBody semantics ([`75e0e60`](https://github.com/wilsonborba/api_for_apps/commit/75e0e60887106c9244fd3a732d532228ff810b5f))
- *(docs#67)* Update author question visual GET 200 header to no-store matching backend presentation middleware ([`7cd9fe6`](https://github.com/wilsonborba/api_for_apps/commit/7cd9fe6db6442f04d7040082cd45451df7e61795))
- *(docs#67)* Describe schema 2 question visual receipt and pinned-attempt contract ([`65cb18c`](https://github.com/wilsonborba/api_for_apps/commit/65cb18c8bfe234ea1f14c4172f4562215fce4db4))
- *(docs#67)* Bind exact visual upload receipt, attempt visual refs, and generator provenance ([`0636273`](https://github.com/wilsonborba/api_for_apps/commit/06362733e5181609d3189d450834789213fa8c48))
- *(docs#67)* Retain accepted V2 routes and parse conditional serde fields ([`16273be`](https://github.com/wilsonborba/api_for_apps/commit/16273be310693d15fc922f2b488cceb78b4931ab))
- *(docs)* Add required headers to cURL samples, Notes 428 status, and Cortex child error statuses ([`c3e4f9f`](https://github.com/wilsonborba/api_for_apps/commit/c3e4f9f54d2e6317d5c2f0242f56c4d25515f5d8))
- *(docs#67)* Add X-CSRF-Token to support cURL samples, map Notes 409/422 without 412, and add Cortex 403/404 statuses ([`64558e6`](https://github.com/wilsonborba/api_for_apps/commit/64558e65d929ac63178b95c8d535f955f3f7192c))
- *(gateway#67)* Derive trusted x-access-level 1 for key-only admin requests to Certifications ([`72f81f7`](https://github.com/wilsonborba/api_for_apps/commit/72f81f7fb9dcffcef2afaaa5088879e2b6a5c58a))
- *(proxy)* Classify app downloads as public routes ([`3e985ff`](https://github.com/wilsonborba/api_for_apps/commit/3e985ff81a435b81fa7d3da42d6bfdad9a2e0f6e))
- *(docs)* Document Annotations app release downloads ([`1830964`](https://github.com/wilsonborba/api_for_apps/commit/1830964280f9daaa1d37670d66bb2c3015f2fbbf))

### Other Changes

- Merge remote-tracking branch 'origin/feature/main' into feature/58-log-streams ([`17bd9b1`](https://github.com/wilsonborba/api_for_apps/commit/17bd9b102787c40264952c51b687f9744ac56c80))
- Add relational frontend telemetry (#59) ([`285ce85`](https://github.com/wilsonborba/api_for_apps/commit/285ce85428fd599f1d9c03c270d2fb233ba68d03))
- Update screen_trail telemetry documentation (#63) ([`75f536d`](https://github.com/wilsonborba/api_for_apps/commit/75f536db835d62f712c9c0edff0ee48d3b6f1537))
- Add the installed-app login handoff (#64) ([`8055554`](https://github.com/wilsonborba/api_for_apps/commit/8055554564f46347eab2e55e22df4603e0dfecb6))
- Report network refusal and test the Valkey swap path (#64) ([`dba4e48`](https://github.com/wilsonborba/api_for_apps/commit/dba4e48f61ff14c8fef6a1df5abc481c2639e940))
- Add installed-app browser continuation (#65) ([`00870e6`](https://github.com/wilsonborba/api_for_apps/commit/00870e65af63759d14a352be808c9e87bfe22f0e))
- Add central Free plan catalog (#66) ([`1fd3e0a`](https://github.com/wilsonborba/api_for_apps/commit/1fd3e0a73db1cc697eceead087de92ed952c858a))
- Add central waitlist and FK-backed support tickets (#57) ([`b2498b7`](https://github.com/wilsonborba/api_for_apps/commit/b2498b79ea11c397eddfb9aab34699f397e78784))
- Add the support ticket user foreign key (#57) ([`f6799fa`](https://github.com/wilsonborba/api_for_apps/commit/f6799facf64505dc337e8621d507944a7e043538))
- Key the rate limiter by the trusted client IP (#69) ([`b300c37`](https://github.com/wilsonborba/api_for_apps/commit/b300c37a96188d7e3122a22349a34360e8b5b262))
- Drop dead rate headers in tests and tools (#69) ([`b35e519`](https://github.com/wilsonborba/api_for_apps/commit/b35e519fda93bbf17f883f79f631c20801fe71ab))
- Forward account display names (#71) ([`8a6a9e1`](https://github.com/wilsonborba/api_for_apps/commit/8a6a9e1ef6c14e6dfebebeae0ff58911b5584846))
- Complete login location and cancellation (#64) ([`f85280a`](https://github.com/wilsonborba/api_for_apps/commit/f85280a376d3e8e3d1a36267fd3d9afe2ceae4e4))
- Strip client permission identity headers (#72) ([`c6ce063`](https://github.com/wilsonborba/api_for_apps/commit/c6ce063777541539b76678d0f016f52591830cb1))
- Enforce ticket constraints on new writes (#68) ([`13877c1`](https://github.com/wilsonborba/api_for_apps/commit/13877c17c4eaeb858780e7c921f2f927ccc2c566))
- Make recording deadline test deterministic (#70) ([`74625d0`](https://github.com/wilsonborba/api_for_apps/commit/74625d03bc9d39e5981b29a6e451663d861f4bc6))
- Expose v2 Annotations gateway routes and central docs (#73) ([`40043f0`](https://github.com/wilsonborba/api_for_apps/commit/40043f012b0eb2d06b64af87173a822f00a107db))
- Merge branch 'feat/74-annotations-exchange-origin' into feature/main ([`c442fe2`](https://github.com/wilsonborba/api_for_apps/commit/c442fe23e1e7de968b396f7c96b25a1b73a1cf72))
- Merge branch 'fix/74-public-origin-privacy' into feature/main (#74) ([`31b28f9`](https://github.com/wilsonborba/api_for_apps/commit/31b28f97474debaebbed26445b710a869a5be6b6))
- Merge branch 'fix/67-central-docs' into feature/main (#67) ([`053efab`](https://github.com/wilsonborba/api_for_apps/commit/053efab1022962f8b13e2f0bcd5bdfe042c101d6))
- Integrate verified app download contracts ([`8b5b636`](https://github.com/wilsonborba/api_for_apps/commit/8b5b636470a4c0b07bf2e8216de9dedec819eae1))

### Documentation

- Record the app catalog foundation (#57) ([`9530fb0`](https://github.com/wilsonborba/api_for_apps/commit/9530fb079d845bfdd47d8cbefcccb838309c23b9))
- *(logs)* Record the stream and retention safety locks (#58) ([`9ce2f74`](https://github.com/wilsonborba/api_for_apps/commit/9ce2f74494f908140fe6aea314c100dd07dd1087))
- Consolidate unreleased observability changes (#58) ([`3000930`](https://github.com/wilsonborba/api_for_apps/commit/30009304d09eb13667934ed0910aa07fa425b0fb))
- *(changelog)* Record relational telemetry changes ([`50ee9ce`](https://github.com/wilsonborba/api_for_apps/commit/50ee9cef3348e6616b32fef13d5121e385b3ba72))
- *(telemetry)* Link screen_trail and transport setup (#63) ([`b009d60`](https://github.com/wilsonborba/api_for_apps/commit/b009d60832dad35a8af751c49fd391848e9f7c25))
- *(auth)* Document the installed-app handoff contracts (#64) ([`9cf60a2`](https://github.com/wilsonborba/api_for_apps/commit/9cf60a26e73356fd16db3fb1a157898324e2dd21))
- *(changelog)* Record the installed-app login handoff (#64) ([`921ee63`](https://github.com/wilsonborba/api_for_apps/commit/921ee631be8a9c10df713adc06708453f1a65d86))
- *(auth)* Document the network refusal answer and Valkey tests (#64) ([`74bf8aa`](https://github.com/wilsonborba/api_for_apps/commit/74bf8aa4cf4c1dc3a660d7fd947fc9a33f1fefd1))
- *(changelog)* Record the handoff review fixes (#64) ([`c424156`](https://github.com/wilsonborba/api_for_apps/commit/c424156bbfabcfe11dd408a9069d37465e6dbc92))
- *(changelog)* Record the trusted rate limit client IP (#69) ([`e05a670`](https://github.com/wilsonborba/api_for_apps/commit/e05a670ccd0e8929b2741babb0428236192e8190))
- *(#67)* Refresh gateway OpenAPI specs and pending-review route docs ([`04a6b57`](https://github.com/wilsonborba/api_for_apps/commit/04a6b57182e4b6af454cdd8fc8d3e0d2bdb9a770))
- *(#67)* Refresh gateway OpenAPI specs from accepted and held source trees ([`1cfddfa`](https://github.com/wilsonborba/api_for_apps/commit/1cfddfad4aa68da0c8f34d52c322d37ca3c77b04))
- *(gateway)* Pin accepted certifications source and eliminate private fallback paths ([`b8379af`](https://github.com/wilsonborba/api_for_apps/commit/b8379afb64da22f95eefa11e4dd49542af97188d))
- *(gateway)* Resolve Cortex and consumer response contracts ([`8411614`](https://github.com/wilsonborba/api_for_apps/commit/841161404132ba4834f07c54e36cd48ea596528b))
- *(gateway#67)* Refresh reviewed OpenAPI artifact ([`3069ed8`](https://github.com/wilsonborba/api_for_apps/commit/3069ed85b56c3e4506a9846a4e58610efa176ef2))
- Integrate reviewed API artifact and source fixes ([`2cbd246`](https://github.com/wilsonborba/api_for_apps/commit/2cbd2464cb16b7d9845121926d7c8ab7276bba39))
- *(gateway)* Add Cortex tool contracts ([`9ef06b8`](https://github.com/wilsonborba/api_for_apps/commit/9ef06b8466f017c50e9baee35acc0afca58c2c25))
- *(gateway)* Use exact heartbeat receipt ([`62fefd4`](https://github.com/wilsonborba/api_for_apps/commit/62fefd4b17de7686d28c2740d8b73d77c58f2dff))
- *(gateway)* Integrate Cortex agent contracts for 1.4.0 ([`2f1896c`](https://github.com/wilsonborba/api_for_apps/commit/2f1896c602f1440e2beae8ff366ed1cd7aff3e30))

### Testing

- *(logs)* Hide expired rows before the next purge tick (#58) ([`9895bf2`](https://github.com/wilsonborba/api_for_apps/commit/9895bf219fd635244107eb7f11bc1d9e45c7803f))
- *(auth)* Drop the dead X-Forwarded-For rate key and use the tunnel header in tools (#69) ([`b51c0ba`](https://github.com/wilsonborba/api_for_apps/commit/b51c0baf9181d71d5f16ed335de890c2945709e6))
- *(logs)* Pause time after recording startup (#70) ([`e944988`](https://github.com/wilsonborba/api_for_apps/commit/e94498824e01d334a99a4af04bc72a35a8cbd05f))
- *(proxy)* Format and clean method assertions ([`fde2f29`](https://github.com/wilsonborba/api_for_apps/commit/fde2f29e3c560c1edbf3ef439bffff378a3d9ea7))

### Miscellaneous Tasks

- *(release)* Synchronize v1.3.0 back to development ([`a5e0729`](https://github.com/wilsonborba/api_for_apps/commit/a5e072939461b3a0624aaf39b17af16a8da569d6))
- *(release)* Synchronize v1.3.0 back to feature main ([`d1aa44f`](https://github.com/wilsonborba/api_for_apps/commit/d1aa44fa3c2d4efdc57003e0f94347e65c5847e0))
- Synchronize app catalog with the completed release ([`4023925`](https://github.com/wilsonborba/api_for_apps/commit/40239259ff5c4d8eab6469c67a0b40ef8004ed76))
- *(v2)* Merge #61 read Cortex v2 logs through SSE ([`10365be`](https://github.com/wilsonborba/api_for_apps/commit/10365be65749e77b99dec67b0964ca92244e9926))
- *(v2)* Merge #62 discover-cortex-rust-contracts ([`d4c1e38`](https://github.com/wilsonborba/api_for_apps/commit/d4c1e385aaf4362398868b7f72c23b74d53f489b))
- *(v2)* Merge #62 refresh-final-contract-source-hashes ([`5796cd2`](https://github.com/wilsonborba/api_for_apps/commit/5796cd2e034470c43e4233d51294258b38652128))
- *(release)* Integrate gateway 1.4.0 ([`d384fc0`](https://github.com/wilsonborba/api_for_apps/commit/d384fc0a8f539a862caaa6b40410139709e10f79))
- *(release)* Synchronize v1.3.0 back to release/main ([`10d8abf`](https://github.com/wilsonborba/api_for_apps/commit/10d8abf71b42b1ef9f3fe7f5df10d594ea61072f))
- *(release)* Preserve gateway release branch history ([`080fc54`](https://github.com/wilsonborba/api_for_apps/commit/080fc5493884f78a828f991abd0c6a398ca398d7))
- *(release)* Release gateway v1.4.0 ([`3c93948`](https://github.com/wilsonborba/api_for_apps/commit/3c939485d33a70cee27ed85e03bc029681217140))
## [1.3.0] - 2026-10-26

### Features

- Register Annotations upstream and browser origin (#53) ([`dc3456f`](https://github.com/wilsonborba/api_for_apps/commit/dc3456f0391f0074afc88556ab478adc7cb17172))
- Merge Annotations registration (#53) ([`0bcb86d`](https://github.com/wilsonborba/api_for_apps/commit/0bcb86d9c71ab8bbc68f63c84aa85a3cdec0d6a6))
- Enforce Annotations admin policy and stream temporary uploads (#54) ([`930a77d`](https://github.com/wilsonborba/api_for_apps/commit/930a77d9ae03cb635cbd9989203840ab48ddcafe))
- Merge Annotations proxy boundary (#54) ([`03d5859`](https://github.com/wilsonborba/api_for_apps/commit/03d58595a712ad3df085a09bd0a9da76fead6b36))
- Merge Annotations gateway integration (#55) ([`b156bb3`](https://github.com/wilsonborba/api_for_apps/commit/b156bb3dd8ce5bcbc03dce4f4972877302ccedd6))
- Allow public removal of Annotations Instant Share items (#56) ([`bf0332c`](https://github.com/wilsonborba/api_for_apps/commit/bf0332c4ab296982d3a16624fe694c8f98f91bc3))
- Merge public Instant Share item removal route (#56) ([`8fa00ef`](https://github.com/wilsonborba/api_for_apps/commit/8fa00efa24753896dd312846c75e477c6c5e6dea))

### Bug Fixes

- *(auth)* Restrict the full user list to administrators (#24) ([`476ca00`](https://github.com/wilsonborba/api_for_apps/commit/476ca006a63bc1498571e888f7cdc39ec1b40c89))
- *(auth)* Merge administrator-only user list (#24) ([`464c8f9`](https://github.com/wilsonborba/api_for_apps/commit/464c8f9e42c56883cdd0e20a66d5f662845618e2))
- *(proxy)* Never forward client credentials to backends (#25) ([`e052f2d`](https://github.com/wilsonborba/api_for_apps/commit/e052f2d15d92719a8b1e9c5b6990418364903f82))
- *(proxy)* Merge credential stripping at the gateway boundary (#25) ([`6ea168c`](https://github.com/wilsonborba/api_for_apps/commit/6ea168cc9da7ffaebec96425840107987ddff43b))
- *(auth)* Compare admin key and CSRF tokens in constant time (#26) ([`ecbfa14`](https://github.com/wilsonborba/api_for_apps/commit/ecbfa14598820aac62f067f6ae4936005617f414))
- *(auth)* Merge constant-time secret comparison (#26) ([`85aa0e8`](https://github.com/wilsonborba/api_for_apps/commit/85aa0e870147cd54d643927bec8161972e94405c))

### Testing

- Verify Annotations contracts and gateway deployment (#55) ([`bba88db`](https://github.com/wilsonborba/api_for_apps/commit/bba88db5c2934f23e5abe710b3af8b920c19433b))
- *(proxy)* Prove the Reports public parent never opens protected children ([`46f09c4`](https://github.com/wilsonborba/api_for_apps/commit/46f09c4cc808cd0435d3a47401a44e5d8f69fdd9))
- *(proxy)* Merge Reports route policy coverage ([`29b4e39`](https://github.com/wilsonborba/api_for_apps/commit/29b4e39c5d5d77055c7355261a8e0c51f3313b1e))

### Miscellaneous Tasks

- *(release)* Synchronize v1.2.1 back to release ([`e33567a`](https://github.com/wilsonborba/api_for_apps/commit/e33567a248ade488c24f1f5d8ff65babf46bd621))
- *(release)* Synchronize v1.2.1 back to development ([`c63a1a4`](https://github.com/wilsonborba/api_for_apps/commit/c63a1a4c6b3232fe826f91821a5fdb7adcd476b7))
- *(release)* Synchronize v1.2.1 back to feature main ([`5adc413`](https://github.com/wilsonborba/api_for_apps/commit/5adc413752ddb7cc160ef38b8b6ea36dafe980cb))
- *(release)* Document v1.3.0 Annotations integration ([`ab0d199`](https://github.com/wilsonborba/api_for_apps/commit/ab0d199f4dc1db3b4197d6a7f8de8c1c6e91ff4c))
- *(docs)* Format secret comparison and refresh central source hashes ([`8a70488`](https://github.com/wilsonborba/api_for_apps/commit/8a70488f65146bd0a0d8fc19e05ad585b7e34999))
- *(release)* Merge v1.3.0 changelog ([`2db660d`](https://github.com/wilsonborba/api_for_apps/commit/2db660d0112d214854064908383cc59b23c19db5))
- *(release)* Promote v1.3.0 to development ([`9742462`](https://github.com/wilsonborba/api_for_apps/commit/97424628eec642fbfabe607301583ff0605ef2ec))
- *(release)* Publish v1.3.0 ([`63f89d6`](https://github.com/wilsonborba/api_for_apps/commit/63f89d6832b4305c60318cb60c001321419a236f))
## [1.2.1] - 2026-10-25

### Bug Fixes

- *(api)* Repair OAuth and verse lookup, render Docs once with local assets ([`df8369a`](https://github.com/wilsonborba/api_for_apps/commit/df8369ac9504ae447e18b12c5ea3d84e0ca3eb5e))
- *(api)* Integrate Rust v1.2.1 corrections and cleanup ([`c1232ba`](https://github.com/wilsonborba/api_for_apps/commit/c1232ba8e995bc18f8605fa92d7136439f57063f))

### Miscellaneous Tasks

- *(release)* Synchronize v1.2.0 back to release ([`51375a3`](https://github.com/wilsonborba/api_for_apps/commit/51375a3f32843f7a55b60747d9b815cb3dbb1a11))
- *(release)* Synchronize v1.2.0 back to development ([`6c24e0e`](https://github.com/wilsonborba/api_for_apps/commit/6c24e0edef108c8fc8a49e6f336425edf76cd0c0))
- *(release)* Synchronize v1.2.0 back to feature main ([`70ad5a5`](https://github.com/wilsonborba/api_for_apps/commit/70ad5a5005247e784d268f36a4b1be01a83214c3))
- *(release)* Promote Rust v1.2.1 fixes to development ([`9f9fd86`](https://github.com/wilsonborba/api_for_apps/commit/9f9fd860024e55a9ffa697588e6c1d5a5053529e))
- *(release)* Publish Rust v1.2.1 ([`321c179`](https://github.com/wilsonborba/api_for_apps/commit/321c179be5a8925ed42e640230518577b21bafcd))
## [1.2.0] - 2026-10-25

### Features

- *(rust)* Port gateway authentication storage and application APIs ([`e0e3d62`](https://github.com/wilsonborba/api_for_apps/commit/e0e3d623f3893d8dfb403d61d9c9f805ef4d4eb2))
- *(docs)* Refresh central source inventory and verify admin live streams ([`16ddbb2`](https://github.com/wilsonborba/api_for_apps/commit/16ddbb233d3011500751b8e2fafb9faef44f0310))
- *(docs)* Detect source changes and reload central contracts without downstream specs ([`11bce41`](https://github.com/wilsonborba/api_for_apps/commit/11bce41bc3f8ae85ee9b421e1a1ea1c1e2ecac2c))

### Bug Fixes

- *(contracts)* Infer typed request models and preserve validation errors ([`bf0c7b4`](https://github.com/wilsonborba/api_for_apps/commit/bf0c7b4210ded60852296d01b416fb87219b8a48))
- *(auth)* Preserve support authorization before request validation ([`84b7296`](https://github.com/wilsonborba/api_for_apps/commit/84b7296107d45d7a14adf485b5d44d4872a95f55))
- *(verification)* Validate workload responses and initialize branded Scalar explicitly ([`548ee40`](https://github.com/wilsonborba/api_for_apps/commit/548ee4098cce701bb1b8c796ad7876e22f6920ed))
- *(runtime)* Preserve required configuration and provider identity validation ([`5cb3c2a`](https://github.com/wilsonborba/api_for_apps/commit/5cb3c2a6bf1dd75e30b27e67196572aee5f3ae60))
- *(auth)* Reject empty provider identities and malformed required configuration ([`24b9fa5`](https://github.com/wilsonborba/api_for_apps/commit/24b9fa5d93a86b9f8c1905dd833d8bf75ecd70e1))

### Refactor

- *(rust)* Retire Python runtime and preserve migration and API contracts ([`f34b5ec`](https://github.com/wilsonborba/api_for_apps/commit/f34b5ec77f1515ac96e89b8c255cc56cb6fdf8a3))
- *(architecture)* Separate Rust adapters and services and verify validation parity ([`0d4d91b`](https://github.com/wilsonborba/api_for_apps/commit/0d4d91be3a737caa5c30fd3093e9f30e066073c7))
- *(rust)* Integrate verified gateway migration ([`aadd525`](https://github.com/wilsonborba/api_for_apps/commit/aadd52525456df78246dea4cb8d9b7ef0576f04c))

### Documentation

- *(api)* Verify request examples and session requirements for central contracts ([`dafc650`](https://github.com/wilsonborba/api_for_apps/commit/dafc650d8cadcecaece612cea524f2762824516d))
- *(api)* Explain API contracts and generate deterministic central documentation ([`3fdad67`](https://github.com/wilsonborba/api_for_apps/commit/3fdad675c8edeb4891e7415f92cee3cb64c1c76b))

### Testing

- *(migration)* Map Python behavior and record reproducible isolated baseline ([`cab2d52`](https://github.com/wilsonborba/api_for_apps/commit/cab2d52d759bcd3d6373bc8602f022ca8c3c368e))
- *(migration)* Integrate Python map and baseline tooling ([`726ac8a`](https://github.com/wilsonborba/api_for_apps/commit/726ac8a9885f74739e1841e46569f787e43925a4))
- *(migration)* Use verified baseline tools for Rust implementation ([`6c73323`](https://github.com/wilsonborba/api_for_apps/commit/6c7332384829654c4decd13cf066fdcce0a8fc3a))

### Miscellaneous Tasks

- *(release)* Synchronize v1.1.0 back to release ([`47498ad`](https://github.com/wilsonborba/api_for_apps/commit/47498ad0baa86322fbf1d7b0d7acbcf8cf23d1e3))
- *(release)* Synchronize v1.1.0 back to development ([`9d11fd0`](https://github.com/wilsonborba/api_for_apps/commit/9d11fd0beac0eb9b8d56e04fe7acafc0f303db78))
- *(release)* Synchronize v1.1.0 back to feature/main ([`11a7f88`](https://github.com/wilsonborba/api_for_apps/commit/11a7f889a1b4781747d10ca3405e4b4e693c685d))
- *(release)* Promote verified Rust gateway to development ([`e343f3f`](https://github.com/wilsonborba/api_for_apps/commit/e343f3fc9d86a58726961517515374c9c7e611b0))
- *(release)* Publish Rust v1.2.0 ([`58de308`](https://github.com/wilsonborba/api_for_apps/commit/58de308afc910257bdaeecf4b24121aa79942fb1))
## [1.1.0] - 2026-10-25

### Features

- *(security)* Enforce admin authorization for diagnostic, metrics, and log streaming routes ([`4823bab`](https://github.com/wilsonborba/api_for_apps/commit/4823bab27c0b565ae9eca458acbe8787b47f24e2))
- *(security)* Enforce server-only telemetry identity and browser origin validation ([`635643e`](https://github.com/wilsonborba/api_for_apps/commit/635643e02744a805d9d17c89c2ce748cabe141dc))
- *(settings)* Add cortex to available apps and register local exchange origins ([`98f39c7`](https://github.com/wilsonborba/api_for_apps/commit/98f39c72927640a25252ba82588735dbfee24f36))
- *(proxy)* Integrate domain_api backend and domain frontend into central gateway ([`7783780`](https://github.com/wilsonborba/api_for_apps/commit/778378074520a107f6c0d0996d80efc5fe0e1cbe))
- *(legal)* Implement terms-of-service/privacy-policy acceptance API ([`92fe067`](https://github.com/wilsonborba/api_for_apps/commit/92fe067daa1695f11a90e9af6f1d58a01c83591d))
- *(telemetry)* Add /v1/client-reports route alias for client error ingestion ([`bd613cb`](https://github.com/wilsonborba/api_for_apps/commit/bd613cb793f320ba749e37f57c873b2c73aea555))
- *(domain)* Proxy /system/health and admin /system/sync-stats routes ([`6a182ea`](https://github.com/wilsonborba/api_for_apps/commit/6a182eaadaa291f4295c463c4c7e00b5547b6dc9))
- *(proxy)* Register wilson_borba_api with public GET and admin-gated mutations ([`fc265ea`](https://github.com/wilsonborba/api_for_apps/commit/fc265eaecb67e415b5ad6d2f618feceeb5e00c00))
- Proxy reports through headless engine ([`50c1934`](https://github.com/wilsonborba/api_for_apps/commit/50c1934ce47d99d1ab4928fcb91c4354168e7999))
- *(settings)* Allow the Reports app in the session exchange ([`ea06d99`](https://github.com/wilsonborba/api_for_apps/commit/ea06d991fef15cc687baa3b73633e00424290ca6))

### Bug Fixes

- Per-request cookie domain, remove dead cortex anonymous-auth router ([`37dd934`](https://github.com/wilsonborba/api_for_apps/commit/37dd93461b32cb34911cc77c5f6db9090ad10740))
- Add cortex.asodya.com to the CORS allowlist ([`9d18e27`](https://github.com/wilsonborba/api_for_apps/commit/9d18e27e1fe60fb4b878cccb95613c3f7ec35fce))
- *(auth)* Add asodya-domain to EXCHANGE_ALLOWED_APPS allowlist ([`fac17f4`](https://github.com/wilsonborba/api_for_apps/commit/fac17f48c187146143f07116b407252fcf60eff3))
- *(auth)* Remove legacy domain key and rely exclusively on asodya-domain ([`3ebb39b`](https://github.com/wilsonborba/api_for_apps/commit/3ebb39bd98b01e3edb0e28641ce9d14e78532b06))
- *(auth)* Support both domain and asodya-domain in EXCHANGE_ALLOWED_APPS and APP_EXCHANGE_ORIGINS ([`691002b`](https://github.com/wilsonborba/api_for_apps/commit/691002bbd36fb97c06bdae568ec06b8633097a6d))
- *(legal)* Add /legal/status and /legal/accept to FORCE_AUTH_PROXY_ROUTES to pass x-uuid header ([`1dea656`](https://github.com/wilsonborba/api_for_apps/commit/1dea6564e209c9683dfcc92581abe9be5c82526a))
- Allow public reports landing reads ([`1321334`](https://github.com/wilsonborba/api_for_apps/commit/1321334ffe1bcd83f502dca37f1219cbc770ce6d))
- Allow Reports browser CORS preflight ([`e6a017b`](https://github.com/wilsonborba/api_for_apps/commit/e6a017b4f284b9a7cec8b1f89235e32c8a06886e))

### Other Changes

- Feature/admin-logs-guard into feature/main ([`98e62d8`](https://github.com/wilsonborba/api_for_apps/commit/98e62d8080caa212509ce1572c2b68b7e966c584))
- Feature/main into development ([`a493131`](https://github.com/wilsonborba/api_for_apps/commit/a493131a55fe16695779685f5540eea3985c1434))
- Merge branch 'feature/main' into development ([`ac07a08`](https://github.com/wilsonborba/api_for_apps/commit/ac07a083bb4b1031629ae6ee41a943a3706c9534))
- Merge branch 'feature/main' into development ([`80bb429`](https://github.com/wilsonborba/api_for_apps/commit/80bb429767ea765c7d5ec7a6e9bd7eaf9e730b21))
- Feature/28-domain-gateway-integration into feature/main ([`ab17d86`](https://github.com/wilsonborba/api_for_apps/commit/ab17d86775fb54d0f02d1cd58734d7ff5c7b8c92))
- Implement terms-of-service/privacy-policy acceptance API (#29) ([`bdae898`](https://github.com/wilsonborba/api_for_apps/commit/bdae8987708cbe9b990c29497c5d5758c5262c45))
- Revert legal-acceptance API, moved to domain_api instead ([`d90dd1c`](https://github.com/wilsonborba/api_for_apps/commit/d90dd1cbfd96a0dcf0ac6789276e5486a6ce5898))
- Fix/exchange-allowed-apps-allowlist into feature/main ([`ca67003`](https://github.com/wilsonborba/api_for_apps/commit/ca670030b3efa0b41f44bd9ef6d23d482c82d5e8))
- Fix/remove-domain-legacy-allowlist into feature/main ([`4bce19b`](https://github.com/wilsonborba/api_for_apps/commit/4bce19b76a250896ea1bfcb27d321cc694eff2da))
- Fix/support-both-domain-and-asodya-domain-exchange-apps into feature/main ([`4023707`](https://github.com/wilsonborba/api_for_apps/commit/4023707dde682a38b8c02d5c21333a2fedf0a53d))
- Merge branch 'feature/remove-legacy-domain-identifier' into feature/main ([`d45cbe9`](https://github.com/wilsonborba/api_for_apps/commit/d45cbe9eb4458f3a7df679d8a6c437c405e8100d))
- Merge branch 'feature/main' into development ([`8d577d8`](https://github.com/wilsonborba/api_for_apps/commit/8d577d8597b09d55464997d9ab728886d6c31b26))
- *(gateway)* Force authentication on /projects/*/files* ([`7922ce2`](https://github.com/wilsonborba/api_for_apps/commit/7922ce2ff350c6e9e4ee0131d45b6b59963a288d))
- Merge branch 'feature/main' into development ([`560ba60`](https://github.com/wilsonborba/api_for_apps/commit/560ba60a2b1f94ed5338fc247abcfdbfb587a2e5))
- Merge branch 'feature/main' into development ([`fb2189e`](https://github.com/wilsonborba/api_for_apps/commit/fb2189e8ef3abf3dfedbd5e44e3c4d1c93024481))
- Merge branch 'feature/wilson-borba-gateway-integration' into feature/main ([`d8012bb`](https://github.com/wilsonborba/api_for_apps/commit/d8012bb6f37ae18cf97adc73a8c237540f43b509))
- Merge branch 'feature/reports-exchange' into feature/reports-gateway ([`b9e279e`](https://github.com/wilsonborba/api_for_apps/commit/b9e279e57573e9635a8ea5c47d67056516e7bcc5))
- Merge branch 'feature/reports-gateway' into feature/main ([`9bcde31`](https://github.com/wilsonborba/api_for_apps/commit/9bcde3171e1aff12190f360e0a9636b19eb6c420))

### Refactor

- *(security)* Restrict log protection rule strictly to /logs* paths ([`1132720`](https://github.com/wilsonborba/api_for_apps/commit/113272004b7864d25d5b61075fda964541e928a3))
- *(telemetry)* Consolidate client-error route to /apps/api/v1/client-error and drop legacy db table ([`e0cefa0`](https://github.com/wilsonborba/api_for_apps/commit/e0cefa05018bb0e26dff31c607f95a83bde720e9))
- Standardize routes under /apps and remove legacy cortex/telemetry aliases ([`53b880f`](https://github.com/wilsonborba/api_for_apps/commit/53b880fadfb7edd18868313773debdd85b687155))
- *(auth)* Remove legacy 'domain' app identifier in favor of 'asodya-domain' ([`fc4b369`](https://github.com/wilsonborba/api_for_apps/commit/fc4b369d7bf3c8b99323b69d4fb88210cccfdfac))

### Documentation

- Exclude telemetry, waitlist, and support endpoints from OpenAPI documentation ([`f19dd9b`](https://github.com/wilsonborba/api_for_apps/commit/f19dd9ba854166a92726d60776f0b632b86ce11e))

### Miscellaneous Tasks

- *(release)* Merge release/v1.0.0 into main ([`5023fa1`](https://github.com/wilsonborba/api_for_apps/commit/5023fa1617a6e7ad7161b88eb050b88708ad1d23))
- *(release)* Sync release/v1.0.0 back to release/main ([`b53de58`](https://github.com/wilsonborba/api_for_apps/commit/b53de58d84aa9544d0de9a33c4fa3fe647e7a189))
- *(release)* Sync release/v1.0.0 back to development ([`eec4c0f`](https://github.com/wilsonborba/api_for_apps/commit/eec4c0f7f94062679f938abc9ef9507830281bd0))
- *(release)* Sync release/v1.0.0 back to feature/main ([`0e07989`](https://github.com/wilsonborba/api_for_apps/commit/0e07989e523a966096a6ff483c7f1ca40ca99c3a))
- *(release)* Sync release/v1.1.0 back to feature/main ([`9eafb5b`](https://github.com/wilsonborba/api_for_apps/commit/9eafb5b7cddf056c0497f2ecbfac491368baa400))
- Regenerate CHANGELOG from conventional commits history ([`a7ce2ab`](https://github.com/wilsonborba/api_for_apps/commit/a7ce2ab184bc718a32f24638f11b831792fc112a))
- *(release)* Integrate Python v1.1.0 baseline ([`524d310`](https://github.com/wilsonborba/api_for_apps/commit/524d310bff0b420f84f77b4494cfbe24f52b1295))
- *(release)* Integrate Python v1.1.0 into development ([`8404db7`](https://github.com/wilsonborba/api_for_apps/commit/8404db778ade0879e741b8187bdaaca15d4c32a6))
- *(release)* Publish Python v1.1.0 ([`21671c6`](https://github.com/wilsonborba/api_for_apps/commit/21671c6316af089ee1700535576d071b9cdc7a1d))

### Revert

- Move legal-acceptance API to domain_api instead of api_for_apps ([`e38ef3d`](https://github.com/wilsonborba/api_for_apps/commit/e38ef3d2bd4198bdfce6d5fa45feefb7da35e48f))
## [1.0.0] - 2026-09-08

### Features

- *(auth)* Implement basic API key auth with protected and open endpoints ([`4912caa`](https://github.com/wilsonborba/api_for_apps/commit/4912caa276eedc348e801627bd30113fd2709740))
- *(routes)* Organized the initial structures for both entities app and user ([`fab1e36`](https://github.com/wilsonborba/api_for_apps/commit/fab1e3629e49280357f92e42dec4f0e6619b1af6))
- *(db)* Created initial structure for user db connections ([`f2ffb43`](https://github.com/wilsonborba/api_for_apps/commit/f2ffb4336ceb55a8d42cfd497d617fdc27cf7a05))
- *(db)* First query into db from api implemented ([`ede40f5`](https://github.com/wilsonborba/api_for_apps/commit/ede40f50c894fd630a20bbd41d551aba2a6bcbf3))
- *(db)* Improved query of all user with firebase + db integration ([`d2af38b`](https://github.com/wilsonborba/api_for_apps/commit/d2af38bdb6cb725f115ab6f5dd80a97f5ce43a3d))
- *(sync)* Created services/handlers/routes for login and sign ([`2b23de1`](https://github.com/wilsonborba/api_for_apps/commit/2b23de1ddeb8e33d483f07f364a999342c026797))
- *(db)* Improved query return for login adding firebase user info ([`161c879`](https://github.com/wilsonborba/api_for_apps/commit/161c879d6c8d666bc403afc8c0100caa164faadf))
- *(auth)* Added a limit rate and hashpassword ([`764208c`](https://github.com/wilsonborba/api_for_apps/commit/764208c42d628a29faf6f370b39040a941bb3e68))
- *(sync)* Created initial endpoint for auth apps ([`0a8035b`](https://github.com/wilsonborba/api_for_apps/commit/0a8035b728ae046790c9d3b7a7a5f7a83e71b62e))
- *(auth)* Added a local proxy apps services redirect ([`0ee93d6`](https://github.com/wilsonborba/api_for_apps/commit/0ee93d6dd209bfae12ad23c4943ecb5a35601322))
- *(sync)* Initial communication with righ sync/auth process ([`27567cf`](https://github.com/wilsonborba/api_for_apps/commit/27567cf59b25a0e00e55bae7cb4b7298d71667e9))
- *(sync)* Implemented a user id redirect for localhost api ([`49b11de`](https://github.com/wilsonborba/api_for_apps/commit/49b11de4a88951f429c05ab487d8d425b23bc182))
- *(app)* Fixed proxy timeout ([`01a793d`](https://github.com/wilsonborba/api_for_apps/commit/01a793deebd3ee1d05ccb6f2ab0b78da3727dc71))
- *(user)* Patch some info about the user ([`e41cc05`](https://github.com/wilsonborba/api_for_apps/commit/e41cc054eaf8a7af30dd502366563c322c447e58))
- *(user)* Created new routes info about user ([`d5f890d`](https://github.com/wilsonborba/api_for_apps/commit/d5f890d09cbe1fc992b6bdc314f1889c718716eb))
- *(proxy)* Improved to return the same code status proxied ([`7868098`](https://github.com/wilsonborba/api_for_apps/commit/7868098338e2deac747dc6c963ed709eb94a0ca6))
- *(auth)* Changed a hardcode string that was wrong ([`66430a0`](https://github.com/wilsonborba/api_for_apps/commit/66430a0e573463b71df267c337a08507df8e946c))
- *(routes)* Added public route allow list for api proxy ([`46ee54e`](https://github.com/wilsonborba/api_for_apps/commit/46ee54e7e05100308a8a2d876357d35f64c4005c))
- *(auth)* Add Supabase session exchange endpoint ([`01e8d08`](https://github.com/wilsonborba/api_for_apps/commit/01e8d08d6a6a1c5383c40933d753bfbd6dba3121))
- *(auth)* Streamline auth flow and add error reporting\n\nRefs #5\nRefs #6\nRefs #7\nRefs #8 ([`e721bda`](https://github.com/wilsonborba/api_for_apps/commit/e721bda85b1af6f35ed15ccf8462d5f33f9b06f7))
- *(auth)* Merge backend-driven auth and report intake\n\nCloses #5\nCloses #6\nCloses #7\nCloses #8 ([`c589269`](https://github.com/wilsonborba/api_for_apps/commit/c589269d210fb9e9197c732408b05d65b981c566))
- *(dal)* Add Alembic migrations ([`d674a17`](https://github.com/wilsonborba/api_for_apps/commit/d674a17b7fdf362db6dadeafd06a630cab127209))
- *(waitlist)* Add extensible public route gateway ([`c7640cd`](https://github.com/wilsonborba/api_for_apps/commit/c7640cd89aa70d7701f54785f535e773674c13e8))
- *(support)* Add cross-app support ticket system ([`916d522`](https://github.com/wilsonborba/api_for_apps/commit/916d522df46c0ba7bd4b0b7b1f191bab0b8c3f27))
- *(support)* Wire real FSM upload for ticket attachments ([`c36482a`](https://github.com/wilsonborba/api_for_apps/commit/c36482a7be54c8614736e07a5c97eabe96667b42))
- *(support)* Implement admin authorization via existing access_level ([`bb0759d`](https://github.com/wilsonborba/api_for_apps/commit/bb0759d8ad2bb3449aa877564cfe67d51be64cbd))
- *(proxy)* Add cortex_api proxy with client app attestation ([`41640db`](https://github.com/wilsonborba/api_for_apps/commit/41640dbc711a498a53d6a358d57a35ef31921a3e))
- *(docs)* Replace Swagger with branded Scalar API reference at /docs ([`f3bbb76`](https://github.com/wilsonborba/api_for_apps/commit/f3bbb76fa03dd4c9aafddc17bf4313d0577d7480))
- *(telemetry)* Client error ingestion pipeline with CouchDB persistence and Redis rate limiting (#22) ([`3869160`](https://github.com/wilsonborba/api_for_apps/commit/38691605a84f94e2bc5d5e69e45e986005340229))

### Bug Fixes

- *(db)* Adjusted load token from json ([`2f6a6f5`](https://github.com/wilsonborba/api_for_apps/commit/2f6a6f5bb6924d73b51451df11c69a22dd043852))
- *(auth)* No api key on headers ([`2f7b68b`](https://github.com/wilsonborba/api_for_apps/commit/2f7b68bc448016f962587085cf9d8dd6e799684e))
- *(auth)* Try block to avoid 500 code ([`9d92287`](https://github.com/wilsonborba/api_for_apps/commit/9d92287a9a83b8c0e1feb85418c0b1d664971432))
- *(proxy)* Fixed query params  for quiz api ([`8cfb498`](https://github.com/wilsonborba/api_for_apps/commit/8cfb498faec712c06a32abdd00b84131ae1b559f))
- *(routes)* Returning sucessful parsed data into string ([`80d96f6`](https://github.com/wilsonborba/api_for_apps/commit/80d96f608f8292bc49927246377b3aefe203c378))
- *(route)* Fixed parsing token ([`df829a6`](https://github.com/wilsonborba/api_for_apps/commit/df829a61e41dd985eacd076a798d69cf57b68ffd))
- *(handlers)* Added some changes that i forgot ([`1e90ea3`](https://github.com/wilsonborba/api_for_apps/commit/1e90ea31766518628f03ef1b87237657f393bf87))
- *(auth)* Forgot to add the accesslevel 3 ([`2c79d71`](https://github.com/wilsonborba/api_for_apps/commit/2c79d712db2c0f846b09b24ff0ff00fc5f964f83))
- *(runtime)* Use Cloudflare production origins ([`baa46a8`](https://github.com/wilsonborba/api_for_apps/commit/baa46a83039d19a324ac8e06c7e5e6a21fefccdd))
- *(runtime)* Merge Cloudflare production origin correction ([`137b9df`](https://github.com/wilsonborba/api_for_apps/commit/137b9df49a436e0d68e332f7d4a0c5a1e34b337f))
- *(dal)* Adopt existing error-report table ([`d682a25`](https://github.com/wilsonborba/api_for_apps/commit/d682a258cb23603dca936bac178bb86b498a8aaf))
- *(auth)* Use Supabase server secret key ([`8a4a751`](https://github.com/wilsonborba/api_for_apps/commit/8a4a751fd72ad6569f5ae69226a769bd11a8bc8f))
- *(auth)* Preserve initiating app through OAuth ([`dc5ac91`](https://github.com/wilsonborba/api_for_apps/commit/dc5ac915ff376e9231dd97d43503187175ba587b))
- *(auth)* Restrict exchange to approved app origins ([`f795e3e`](https://github.com/wilsonborba/api_for_apps/commit/f795e3e7111bac187d1d7dc302c97442d4363c59))
- Read Supabase password tokens from response root ([`3bb5abc`](https://github.com/wilsonborba/api_for_apps/commit/3bb5abc48ac590121bd7420a7e8af37f46cbe100))
- Restore Redis session lookup in app proxy ([`7d4b25f`](https://github.com/wilsonborba/api_for_apps/commit/7d4b25f2fbecfe575ca6bfa2360b2ca3b8f1d349))
- Expose Supabase password reset rejection ([`8a10d37`](https://github.com/wilsonborba/api_for_apps/commit/8a10d379087390c7adcaf5431aa4a4c63a418069))
- Keep password reset provider detail in server logs ([`0822d2c`](https://github.com/wilsonborba/api_for_apps/commit/0822d2c80ab60de587bc884f2abd21dce499b1b8))
- *(cors)* Expand CORS allow_origin_regex for local network IPs and handle preflight headers ([`404ee87`](https://github.com/wilsonborba/api_for_apps/commit/404ee87a3ae7dcbd22717af232f9476d15ba2e81))
- *(support)* Mount support router under /apps/{app}/v1/support ([`7f2e679`](https://github.com/wilsonborba/api_for_apps/commit/7f2e679543b8e88bf7061e2c90e124c10478d613))
- *(exchange)* Register cortex in SSO exchange allowlist ([`9be1c35`](https://github.com/wilsonborba/api_for_apps/commit/9be1c35e7aa9c0fbd63d9f4b80d09bdba94ab414))

### Other Changes

- Initial commit ([`4f7225b`](https://github.com/wilsonborba/api_for_apps/commit/4f7225b0f75c3bca41054c1a3fa6e4690e663e8b))
- Allow fallback to user auth when admin key invalid ([`a387d5a`](https://github.com/wilsonborba/api_for_apps/commit/a387d5aafde99cd74a4dc520b84f0945159e18f5))
- Add public proxy allowlist for unauthenticated routes ([`7806185`](https://github.com/wilsonborba/api_for_apps/commit/78061855dc1dc57808392659ef1cba73cf4e06e4))
- Merge pull request #1 from wilsonborba/codex/implement-public-proxy-for-local-api

Allow public proxy allowlist for unauthenticated routes ([`7229a92`](https://github.com/wilsonborba/api_for_apps/commit/7229a927cfc3b329714041ad6481a61d0fa3a0ae))
- Merge branch 'feature/main' into codex/implement-public-proxy-for-local-api-vq4pn4 ([`23c5a13`](https://github.com/wilsonborba/api_for_apps/commit/23c5a138eeb8e93cdeab48b0d961c75c58010350))
- Merge pull request #2 from wilsonborba/codex/implement-public-proxy-for-local-api-vq4pn4

Allow public proxy allowlist and fall back to user auth on invalid admin key ([`ea7688d`](https://github.com/wilsonborba/api_for_apps/commit/ea7688d1e59798eedb35ea5c2ff6bcbb3d52d7c0))
- Centralize Supabase session exchange ([`4534ca6`](https://github.com/wilsonborba/api_for_apps/commit/4534ca6699c6f63259b368f79bba8b2cf0f22c3e))
- Add DAL Alembic migrations ([`b7673a7`](https://github.com/wilsonborba/api_for_apps/commit/b7673a7d8656a55b5d796a07c50c2b24988275b7))
- Replace requirements with pyproject ([`c543333`](https://github.com/wilsonborba/api_for_apps/commit/c54333307690d8c36b7c0f8e2079472622cdcac3))
- Replace requirements with pyproject ([`91c1a42`](https://github.com/wilsonborba/api_for_apps/commit/91c1a4282bc7c407b004ffe55cbbb6f0f8a9317a))
- Adopt existing error-report table ([`2f027bf`](https://github.com/wilsonborba/api_for_apps/commit/2f027bf750d26500376cce90ad7aff2e8d74deda))
- Use Supabase server secret key ([`9eb6435`](https://github.com/wilsonborba/api_for_apps/commit/9eb643598c7d7940377f7c18442127987666fb55))
- Preserve initiating app through OAuth ([`8032264`](https://github.com/wilsonborba/api_for_apps/commit/8032264c6ebbe195c9fea8d6beb674d8a00f3610))
- Restrict exchange to approved app origins ([`d518051`](https://github.com/wilsonborba/api_for_apps/commit/d51805173cf72e498b5c3872b44f843883a0fec2))
- Read Supabase password tokens from response root ([`2bc9fc7`](https://github.com/wilsonborba/api_for_apps/commit/2bc9fc7b0c2d2f4dfb7eb6c0d94182227077185b))
- Restore Redis session lookup in app proxy ([`1fc8aa4`](https://github.com/wilsonborba/api_for_apps/commit/1fc8aa4ed69dc570d477f98cd3434cfb941d255a))
- Expose Supabase password reset rejection ([`0e3a622`](https://github.com/wilsonborba/api_for_apps/commit/0e3a622c4d294f3f71fa9d370c1af93cdfc666b5))
- Keep password reset provider detail server-side ([`c990b52`](https://github.com/wilsonborba/api_for_apps/commit/c990b527c1ad47596798bad3769e6a94eef829ce))
- Add public Certifications waitlist gateway ([`edcfb44`](https://github.com/wilsonborba/api_for_apps/commit/edcfb447549c932838eafa718265765d7fd3da6a))
- Add cross-app support ticket system ([`ae4dbbc`](https://github.com/wilsonborba/api_for_apps/commit/ae4dbbc8a50eadd2270e0d838faf47af71820b89))
- Mount support router under /apps/{app}/v1/support ([`869f1e2`](https://github.com/wilsonborba/api_for_apps/commit/869f1e20f9a74cce53a78ed85243274e4766da13))
- Single role-scoped support endpoint at /apps/support/v1 ([`1f14925`](https://github.com/wilsonborba/api_for_apps/commit/1f14925813b0096261290b0761bacc5935bd9f5d))
- Merge feature/support-fsm-attachments into feature/main ([`16ce180`](https://github.com/wilsonborba/api_for_apps/commit/16ce180e5d1a168dab9497c89b6d749c82b529a5))
- Merge feature/support-admin-authorization into feature/main ([`1a97aa5`](https://github.com/wilsonborba/api_for_apps/commit/1a97aa50fd77b70f60d9cab2284e847dbab88f84))
- Feature/19-cortex-proxy-attestation into feature/main ([`70eaa4f`](https://github.com/wilsonborba/api_for_apps/commit/70eaa4f45d8439615db6515eb9ea77732762b6ec))
- Fix/21-register-cortex-exchange-app into feature/main ([`397f269`](https://github.com/wilsonborba/api_for_apps/commit/397f269c9030eded4e06b2fcfbb551209ca66807))
- Merge branch 'feature/main' into development ([`e22dbd8`](https://github.com/wilsonborba/api_for_apps/commit/e22dbd8f110800b26e240195e3a235aa4e83f292))

### Refactor

- *(auth)* Distinguish app context from exchange token ([`92c8f7a`](https://github.com/wilsonborba/api_for_apps/commit/92c8f7a298628d127b91e694a56a1fa12114690b))
- *(auth)* Centralize Supabase session exchange ([`6d01c8b`](https://github.com/wilsonborba/api_for_apps/commit/6d01c8b0149be946eac8dbb330e53fede76d7439))
- *(support)* Single role-scoped endpoint at /apps/support/v1 ([`5ed3d06`](https://github.com/wilsonborba/api_for_apps/commit/5ed3d066e15bd49691b7259b33f6f1504ce2a7bd))

### Miscellaneous Tasks

- *(env)* Created initial env struct for api/middleware ([`114d802`](https://github.com/wilsonborba/api_for_apps/commit/114d8029bc841ed80efe6251fe3c4eb5f5cd2075))
- *(env)* Created initial route for testing ([`04d4d4b`](https://github.com/wilsonborba/api_for_apps/commit/04d4d4b050c4f09839c764a30632c136385313d4))
- *(docs)* Missed commit the changelog file ([`9ded59e`](https://github.com/wilsonborba/api_for_apps/commit/9ded59ebaee3241dcc56f85cbd0ee066e63bbd00))
- *(release)* Adjusted the bash run application for prod and dev ([`07e4bf7`](https://github.com/wilsonborba/api_for_apps/commit/07e4bf74424a4c1212b1f348a92591ba99bfa496))
- *(release)* Created a install bash script for systemctl service ([`eea1d0d`](https://github.com/wilsonborba/api_for_apps/commit/eea1d0d956043a921bc3833d78314d079a55aebe))
- *(runtime)* Configure gateway endpoints ([`c3c438f`](https://github.com/wilsonborba/api_for_apps/commit/c3c438f3a46a67974a055f29cbc00eb044f466b3))
- *(runtime)* Merge gateway endpoint configuration ([`019abfa`](https://github.com/wilsonborba/api_for_apps/commit/019abfa5db39ff882ee8c8b968625ca4f199f73a))
<!-- generated by git-cliff -->
