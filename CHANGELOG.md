# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.18.1] - 2026-12-30

### Features

- *(auth)* Allow cli native handoff platform for tasks (#126) ([`cc6c769`](https://github.com/wilsonborba/api_for_apps/commit/cc6c769c7448aaeb53022b701bf8d17b71162adb))

### Other Changes

- Merge branch 'main' into development ([`5bc61b0`](https://github.com/wilsonborba/api_for_apps/commit/5bc61b0ac1b983c0482aa31e3f80740ac85f49d3))
- Merge branch 'development' into feature/main ([`58853a6`](https://github.com/wilsonborba/api_for_apps/commit/58853a65c0cabcffea41a2d97ff6318317a7089b))

### Miscellaneous Tasks

- *(gitflow)* Merge feature/126-tasks-cli-handoff-platform into feature/main ([`704a89e`](https://github.com/wilsonborba/api_for_apps/commit/704a89ea8d19a4fbea0616ae546037967163c9f9))
- *(gitflow)* Promote feature/main to development for v1.17.5 ([`6fd502d`](https://github.com/wilsonborba/api_for_apps/commit/6fd502d03882bcd8ec16a39dab5f5a3e9b92307f))
## [1.18.0] - 2026-12-30

### Features

- *(parallax)* Register parallax_api upstream on 8115, proxy routes, and update OpenAPI (#125) ([`b0fda89`](https://github.com/wilsonborba/api_for_apps/commit/b0fda896f810426f703bf16d9bf325a2eb77ef2e))

### Other Changes

- Merge branch 'feature/125-parallax-v2-gateway' into feature/main ([`e338ff5`](https://github.com/wilsonborba/api_for_apps/commit/e338ff5989885e033fd9320dcbd79072896ceccb))
- Merge branch 'feature/main' into development ([`88b15d8`](https://github.com/wilsonborba/api_for_apps/commit/88b15d8eee50b2c7ba68a220c0207524fa8e0393))
- Merge branch 'release/v1.18.0' into main ([`0f637ad`](https://github.com/wilsonborba/api_for_apps/commit/0f637ad3eeb908768aa9811d7f7e3cdbf1658ad3))

### Miscellaneous Tasks

- *(gitflow)* Back-merge main v1.17.4 into development ([`9aa919c`](https://github.com/wilsonborba/api_for_apps/commit/9aa919c2c6db139bcde4a9fb0c307063d9e02c48))
- *(gitflow)* Back-merge development v1.17.4 into feature/main ([`e17b749`](https://github.com/wilsonborba/api_for_apps/commit/e17b7490cdff158e6a5efcccd0751845168fdbd7))
## [1.17.4] - 2026-12-29

### Bug Fixes

- *(cors)* Merge Access-Control-Expose-Headers into one header value (#124) ([`bc2f19a`](https://github.com/wilsonborba/api_for_apps/commit/bc2f19ac181065ee81ca9cd1f3e5c1fb8e18cabb))

### Miscellaneous Tasks

- *(gitflow)* Back-merge v1.17.3 into development ([`db22f2f`](https://github.com/wilsonborba/api_for_apps/commit/db22f2f10cd86dadaef03f888520095ab4c10365))
- *(gitflow)* Back-merge v1.17.3 into feature/main ([`7d76ae8`](https://github.com/wilsonborba/api_for_apps/commit/7d76ae892c7e5649e59203c493157635fe0ca14a))
- *(gitflow)* Merge feature/124-merge-cors-expose-headers into feature/main ([`4081e74`](https://github.com/wilsonborba/api_for_apps/commit/4081e74883437692e67c7a4e2fb8a2dbb52e719c))
- *(gitflow)* Promote feature/main to development for v1.17.4 ([`a91d788`](https://github.com/wilsonborba/api_for_apps/commit/a91d788655f2eabccc6de942c3c18e80d0ccacb7))
- *(release)* Release api_for_apps v1.17.4 (#124) ([`3544cf6`](https://github.com/wilsonborba/api_for_apps/commit/3544cf6bc1236924878e33ddb12d03510fcbd5c0))
## [1.17.3] - 2026-12-29

### Features

- *(downloads,auth)* Add tasks native handoff platforms and macOS DMG routes for certifications and cortex ([`aadd941`](https://github.com/wilsonborba/api_for_apps/commit/aadd941ea9556b91227e632d8813f0da8edc848b))
- *(downloads)* Expose cortex iOS manual IPA metadata catalog ([`76b4ac8`](https://github.com/wilsonborba/api_for_apps/commit/76b4ac8cfcbf67402d240b2bb927ec905613c050))

### Bug Fixes

- *(annotations)* Use long stream timeout for release binary downloads ([`47302dd`](https://github.com/wilsonborba/api_for_apps/commit/47302ddc0f4b6b0683d703b31ee50800a01f214c))
- *(support)* Auto-sync app catalog, expose attachment CORS headers, enrich ticket subjects, and reject empty uploads (#124) ([`775adf7`](https://github.com/wilsonborba/api_for_apps/commit/775adf7a51522e7e6685108eb428cb253df1bb41))

### Other Changes

- Merge branch 'main' into development ([`36f7d78`](https://github.com/wilsonborba/api_for_apps/commit/36f7d783e25bbb89461f400d5a9411758ea5b2d3))
- Merge branch 'main' into development ([`29a004f`](https://github.com/wilsonborba/api_for_apps/commit/29a004f82e6c4f438e1145d0e7980793eb22b94e))
- Proxy Annotations AI task extraction SSE stream without buffering ([`2e73df4`](https://github.com/wilsonborba/api_for_apps/commit/2e73df417e6c95102a534cb0d6fe80a9abf07053))
- Merge branch 'main' into development ([`cda1711`](https://github.com/wilsonborba/api_for_apps/commit/cda1711852accd6d088b6a8ce098e41104b977fc))
- Merge feature/124-support-catalog-attachments-cors into feature/main ([`067d57e`](https://github.com/wilsonborba/api_for_apps/commit/067d57eb2e5e9b0e3bdee000e1da246b6e976795))
- Merge feature/main into development for v1.17.3 ([`c5fc60e`](https://github.com/wilsonborba/api_for_apps/commit/c5fc60e92e0cb750fa703d51e1b80075cc6d77d3))

### Miscellaneous Tasks

- *(gitflow)* Synchronize development with v1.17.2 ([`2b65279`](https://github.com/wilsonborba/api_for_apps/commit/2b65279ab848777bdac51f07bd21b6013fc55c6b))
- *(gitflow)* Sync main into development ([`d801cc1`](https://github.com/wilsonborba/api_for_apps/commit/d801cc15b3517abe970c3cd884e00a5b653a6af8))
- *(gitflow)* Back-merge v1.17.0 into feature/main ([`d050ae2`](https://github.com/wilsonborba/api_for_apps/commit/d050ae2ac03811fd38b3a58d5f97f6a73f5f6a02))
- *(gitflow)* Sync feature/main with main ([`3db995a`](https://github.com/wilsonborba/api_for_apps/commit/3db995adaa39002b01b4ef8e6e4476d1b09fc0be))
- *(release)* Publish api_for_apps v1.17.3 ([`21ce53c`](https://github.com/wilsonborba/api_for_apps/commit/21ce53c9a7201b1f21ca1e075af764340b1cf7dc))
## [1.17.2] - 2026-12-27

### Bug Fixes

- *(support,downloads,docs)* Fix PG uuid cast, add Parallax download proxy routes, scrub OpenAPI for v1.17.2 ([`551df3f`](https://github.com/wilsonborba/api_for_apps/commit/551df3f377214c30dd1762a5dc6920518909c9a4))

### Other Changes

- Merge pull request #123 from wilsonborba/fix/122-support-uuid-parallax-downloads-openapi

fix(support,downloads,docs): fix PG uuid cast, add Parallax download proxy routes, scrub OpenAPI for v1.17.2 ([`28146d7`](https://github.com/wilsonborba/api_for_apps/commit/28146d715f96cc5fbff63f6793529adc7eae500e))

### Miscellaneous Tasks

- *(release)* Publish api_for_apps v1.17.2 ([`bd89896`](https://github.com/wilsonborba/api_for_apps/commit/bd89896bc275cf431402c4d94753a3e0fabfef8d))
## [1.17.1] - 2026-12-27

### Bug Fixes

- *(security)* Sanitize public OpenAPI assets, defaults, and docs for v1.17.1 ([`65b20a0`](https://github.com/wilsonborba/api_for_apps/commit/65b20a0f8553f67536cfd279b3e0878bdda5dff0))

### Other Changes

- Merge pull request #121 from wilsonborba/fix/120-sanitize-public-openapi-assets

fix(security): sanitize public OpenAPI assets, defaults, and docs for v1.17.1 ([`c495e45`](https://github.com/wilsonborba/api_for_apps/commit/c495e45e05cd5a2a0ffc3c58478bacc675a2996e))

### Miscellaneous Tasks

- *(gitflow)* Back-merge v1.17.0 into development ([`b049565`](https://github.com/wilsonborba/api_for_apps/commit/b049565c96092d552078970aeef37139b4ef2b80))
## [1.17.0] - 2026-12-27

### Features

- *(gateway)* Expose Tasks public download proxy routes ([`a959bfb`](https://github.com/wilsonborba/api_for_apps/commit/a959bfb99f61411dfec6621b85becd4166ab1360))

### Other Changes

- Merge pull request #119 from wilsonborba/feature/118-tasks-download-proxy

feat(gateway): expose Tasks public download proxy routes ([`465d8a5`](https://github.com/wilsonborba/api_for_apps/commit/465d8a58ffe66dadc9a806de11b160cc1e413568))

### Miscellaneous Tasks

- *(gitflow)* Back-merge v1.16.2 into development ([`e222956`](https://github.com/wilsonborba/api_for_apps/commit/e2229563a24291d5a87e8be4c624d323690eb3f0))
- *(gitflow)* Back-merge v1.16.2 into feature/main ([`d18c439`](https://github.com/wilsonborba/api_for_apps/commit/d18c43977b2d0a44d962b3b6be90966fc8afda35))
- *(gitflow)* Promote feature/main to development for v1.17.0 ([`deb9140`](https://github.com/wilsonborba/api_for_apps/commit/deb9140bec34a1e981a4e5beb3efe8167d734b9a))
- *(release)* Release v1.17.0 ([`302eb6c`](https://github.com/wilsonborba/api_for_apps/commit/302eb6c4285eb1af042439f1d06dc5264a8ed492))
## [1.16.2] - 2026-12-26

### Bug Fixes

- *(profile)* Add Redis avatar cache, versioned URLs, and CORS/CORP headers ([`d057d26`](https://github.com/wilsonborba/api_for_apps/commit/d057d2608df0c3ed4e9fc1bc17a19e683f84b7c8))
- *(docs)* Minimize gateway_contracts.json diff for profile and avatar routes ([`fc07c4c`](https://github.com/wilsonborba/api_for_apps/commit/fc07c4cacccd1584b5e11e277fbc0d53dbb34cac))

### Other Changes

- Merge pull request #117 from wilsonborba/feature/116-avatar-cache-cors-persistence

fix(profile): add Redis avatar cache, versioned URLs, and CORS/CORP headers ([`6ac9e7e`](https://github.com/wilsonborba/api_for_apps/commit/6ac9e7e363890fa8f570f3c6f581dc86419b1b83))

### Miscellaneous Tasks

- *(gitflow)* Back-merge v1.16.1 into development ([`9763566`](https://github.com/wilsonborba/api_for_apps/commit/97635666cf158ab08e9594e9d647546423dd43d9))
- *(gitflow)* Back-merge v1.16.1 into feature/main ([`1578e92`](https://github.com/wilsonborba/api_for_apps/commit/1578e928231099c236d5f3caffd56813d73d1b19))
- *(gitflow)* Promote feature/main to development for v1.16.2 ([`9bb5449`](https://github.com/wilsonborba/api_for_apps/commit/9bb54491deb34a9ce6a48c7908117632b059d3a6))
- *(release)* Publish v1.16.2 ([`983ee3b`](https://github.com/wilsonborba/api_for_apps/commit/983ee3b12079c000ef94fbffd5280638c0c9667e))
## [1.16.1] - 2026-12-26

### Bug Fixes

- *(catalog)* Register parallax app and origin in exchange allowlist ([`5c9fdb2`](https://github.com/wilsonborba/api_for_apps/commit/5c9fdb2cf806354bcde24148e5f5a949709b3f2a))

### Other Changes

- Merge pull request #115 from wilsonborba/feature/114-register-parallax-origin

fix(catalog): register parallax app and origin in exchange allowlist ([`cae7ca8`](https://github.com/wilsonborba/api_for_apps/commit/cae7ca8f858ee9d7ef6f856b7dc94e93d5b28b96))

### Miscellaneous Tasks

- *(gitflow)* Back-merge v1.16.0 into development ([`e011fa3`](https://github.com/wilsonborba/api_for_apps/commit/e011fa3a0b057e06e0d62f5621a7a5e8df1565ef))
- *(gitflow)* Back-merge v1.16.0 into feature/main ([`aeedd57`](https://github.com/wilsonborba/api_for_apps/commit/aeedd576b1a5337dec18da00aa401bf1025716dc))
- *(gitflow)* Promote feature/main to development for v1.16.1 ([`14cb7be`](https://github.com/wilsonborba/api_for_apps/commit/14cb7be12ff2c65401cf565efe8f2393bbf1f0c3))
- *(release)* Publish v1.16.1 ([`10aef1e`](https://github.com/wilsonborba/api_for_apps/commit/10aef1e7d88d5177fb124cb8e99be249584fe703))
## [1.16.0] - 2026-12-26

### Features

- *(tasks)* Register tasks backend upstream, proxy routes, public task route, live logs, and central docs ([`9310939`](https://github.com/wilsonborba/api_for_apps/commit/93109397c6abb5523a773d68a8edeba008a3b44c))
- *(annotations)* Allow authenticated POST /tasks/* proxy routes and sync OpenAPI for AI drafts ([`8944145`](https://github.com/wilsonborba/api_for_apps/commit/894414561dd9faa282d943e6110c09dbd67a65df))
- *(admin)* Add waitlist CRUD and import, user patch, and platform rules ([`c206e8e`](https://github.com/wilsonborba/api_for_apps/commit/c206e8e15c2d65fdaf7b70f89cf6edaec78b435d))
- *(support)* Add ticket metadata migration, attachment stream, status/update/internal-notes routes, and reports lifecycle events ([`3305120`](https://github.com/wilsonborba/api_for_apps/commit/330512082b417080c0d4c58d6215475bf4707c98))
- *(profile)* Add user_profile_details migration, /user/profile/v1/, and /user/avatar/v1/ FSM endpoints ([`dc3c614`](https://github.com/wilsonborba/api_for_apps/commit/dc3c614379a2b7f79ab6068a0b349f1c74ca736c))
- *(catalog)* Register supports, profile, admin, and oryzelo apps and exchange origins ([`87fc6ed`](https://github.com/wilsonborba/api_for_apps/commit/87fc6ed3aa9f8bfa899d9398f6ae5e37161fdebd))

### Bug Fixes

- *(admin)* Expose waitlist user_uuid_id, clean contract diff, and sync feature/main ([`5fe0917`](https://github.com/wilsonborba/api_for_apps/commit/5fe0917879388038281afb880245c1c32560cbde))
- *(gateway)* Allow public domain landing cache routes and sync OpenAPI ([`a7e922b`](https://github.com/wilsonborba/api_for_apps/commit/a7e922b0723c1ab738190e8262c4c4700a7e081b))

### Other Changes

- Merge pull request #101 from wilsonborba/feature/100-tasks-gateway-registration

feat(tasks): register tasks backend upstream, proxy routes, public task route, live logs, and central docs ([`47a0a00`](https://github.com/wilsonborba/api_for_apps/commit/47a0a00ac51cf64baaab52cbbedd12683c0cd094))
- Merge pull request #103 from wilsonborba/feature/102-annotations-task-draft-routes

feat(annotations): allow authenticated POST /tasks/* proxy routes and sync OpenAPI for AI drafts ([`80216df`](https://github.com/wilsonborba/api_for_apps/commit/80216df16c6296c047e2711cb0c01f95b7b7a246))
- Merge pull request #108 from wilsonborba/feature/104-register-v3-apps

feat(catalog): register supports, profile, admin, and oryzelo apps and exchange origins (ASB.1) ([`4969aac`](https://github.com/wilsonborba/api_for_apps/commit/4969aacf592320a473d8dfbb31662d481d6aecdf))
- Merge pull request #109 from wilsonborba/feature/105-user-profile-avatar

feat(profile): add user_profile_details migration, /user/profile/v1/, and /user/avatar/v1/ FSM endpoints ([`cb085ad`](https://github.com/wilsonborba/api_for_apps/commit/cb085ad73d29ff12572e1cffc41c3261e88b3685))
- Merge pull request #110 from wilsonborba/feature/106-support-metadata-attachments

feat(support): add ticket metadata migration, attachment stream, status/update/internal-notes, and reports events ([`2d7ab8f`](https://github.com/wilsonborba/api_for_apps/commit/2d7ab8fe6e449e5a06b9fcfb4bba8878f20a0cb9))
- Merge pull request #111 from wilsonborba/feature/107-admin-waitlist-users-rules

feat(admin): add waitlist CRUD and import, user patch, and platform rules (#107) ([`017d2ea`](https://github.com/wilsonborba/api_for_apps/commit/017d2ea9037279ba5e034fe07d1fec321737e559))
- Merge pull request #113 from wilsonborba/feature/112-domain-public-routes-openapi

fix(gateway): allow public domain landing cache routes and sync OpenAPI ([`069080c`](https://github.com/wilsonborba/api_for_apps/commit/069080ce008fa20a6b927faf3e59089bbb7ba224))

### Miscellaneous Tasks

- *(gitflow)* Synchronize development with v1.15.1 ([`43bbdf6`](https://github.com/wilsonborba/api_for_apps/commit/43bbdf63e9f1b1c807fd9d0886fd6ab64ee7645e))
- *(gitflow)* Synchronize feature line with v1.15.1 ([`0e9d458`](https://github.com/wilsonborba/api_for_apps/commit/0e9d45881201b2b404ba413da8494178b9d16fbd))
- Merge feature/main into feature/105-user-profile-avatar ([`6afa035`](https://github.com/wilsonborba/api_for_apps/commit/6afa035697c0726bcc333a539e19fce29a995486))
- *(support)* Sync feature/106-support-metadata-attachments with origin/feature/main ([`074702c`](https://github.com/wilsonborba/api_for_apps/commit/074702c075fde3d81019ec1c1d1d0006dfe333d8))
- *(gitflow)* Promote feature/main to development for v1.16.0 ([`f8c7e1c`](https://github.com/wilsonborba/api_for_apps/commit/f8c7e1cd7ddf177eda5a99bded044c526e89a23e))
- *(release)* Publish v1.16.0 ([`bd32b70`](https://github.com/wilsonborba/api_for_apps/commit/bd32b70e4f41bee01121ac3af5aaa0555ad1e8c4))
## [1.15.1] - 2026-12-26

### Bug Fixes

- *(oauth)* Strip leaked Supabase params and set prompt=select_account for Google (#99) ([`e037029`](https://github.com/wilsonborba/api_for_apps/commit/e0370290d5707f287cedc63b4cae66c67459ec0b))

### Other Changes

- Integrate Google OAuth redirect cleanup (#99) ([`454fc04`](https://github.com/wilsonborba/api_for_apps/commit/454fc04c2913ad873bb54fed3b6e27e725ae1397))

### Miscellaneous Tasks

- *(gitflow)* Synchronize development with v1.15.0 ([`bf4845a`](https://github.com/wilsonborba/api_for_apps/commit/bf4845a575af4547bf2ef97bc4da3dccae173a88))
- *(gitflow)* Synchronize feature line with v1.15.0 ([`63c223f`](https://github.com/wilsonborba/api_for_apps/commit/63c223fdc10d6029477d2e22ba5217894d6ad379))
- *(gitflow)* Promote feature/main to development for v1.15.1 ([`2da8254`](https://github.com/wilsonborba/api_for_apps/commit/2da8254ca8138b287ed22c35c834038785012fcd))
- *(release)* Publish v1.15.1 ([`806a78b`](https://github.com/wilsonborba/api_for_apps/commit/806a78b9a5e4fbe553d4fdaf7eb48c8760d6ea66))
## [1.15.0] - 2026-12-24

### Features

- *(cortex)* Expose stable desktop release metadata and Linux GUI archive ([`592a1ce`](https://github.com/wilsonborba/api_for_apps/commit/592a1ce6343a136c480cd37618a854fd41a1224a))

### Other Changes

- Merge pull request #98 from wilsonborba/feature/97-cortex-desktop-downloads

feat(cortex): expose stable desktop releases and verified Linux GUI archive ([`74e8d5f`](https://github.com/wilsonborba/api_for_apps/commit/74e8d5f8c690d2092add6fd8314578557d109baf))

### Miscellaneous Tasks

- *(gitflow)* Synchronize development with v1.14.1 ([`d971bb3`](https://github.com/wilsonborba/api_for_apps/commit/d971bb39a3c7e5eb6883d55e00515c858c160fdc))
- *(gitflow)* Synchronize feature line with v1.14.1 ([`6c4ddf5`](https://github.com/wilsonborba/api_for_apps/commit/6c4ddf5bfeb255f4ddb17c89490c064f99038b46))
- *(gitflow)* Promote feature/main to development for v1.15.0 ([`32cd876`](https://github.com/wilsonborba/api_for_apps/commit/32cd8766ec75b8a4464c321f407165e4d97f6ecc))
- *(release)* Publish v1.15.0 ([`1717048`](https://github.com/wilsonborba/api_for_apps/commit/1717048b90aa13919dfe21ce882cfff84ea23c46))
## [1.14.1] - 2026-12-23

### Features

- *(annotations)* Expose macOS installer downloads ([`7ca97f1`](https://github.com/wilsonborba/api_for_apps/commit/7ca97f12dd20aaae6aa79615c54a57b02542494e))

### Other Changes

- Merge pull request #96 from wilsonborba/feature/95-annotations-macos-installer

Expose the Annotations macOS installer through the gateway ([`224e925`](https://github.com/wilsonborba/api_for_apps/commit/224e92537ecd07c8c7a7d09fa59d1fa9289e2079))

### Miscellaneous Tasks

- *(gitflow)* Synchronize development with v1.14.0 ([`48f843e`](https://github.com/wilsonborba/api_for_apps/commit/48f843ecff940fa10e4b85424d61e65d296a07bd))
- *(gitflow)* Synchronize feature line with v1.14.0 ([`f97103a`](https://github.com/wilsonborba/api_for_apps/commit/f97103aac53defc7f0701dc1c61f65cb30d07b97))
- *(gitflow)* Promote feature/main to development for v1.14.1 ([`918ec42`](https://github.com/wilsonborba/api_for_apps/commit/918ec421e721c9e79c7e9c3737acbf0b80ecc981))
- *(release)* Publish v1.14.1 ([`eb139dc`](https://github.com/wilsonborba/api_for_apps/commit/eb139dc0216a906b6c18e6b0dd50f1524c27eced))
## [1.14.0] - 2026-12-23

### Other Changes

- Forward authenticated Annotations voice transcription ([`e0a6caa`](https://github.com/wilsonborba/api_for_apps/commit/e0a6caa31ab26deeabaf6d8695670164c1f1f91d))
- Document the voice transcription response envelope ([`d359766`](https://github.com/wilsonborba/api_for_apps/commit/d359766d12dd8690b053f34138e6bcc0749d6229))
- Publish the generated voice API contract ([`e17a213`](https://github.com/wilsonborba/api_for_apps/commit/e17a213066b43b69ea097b9d79acbd0bf4b82e0a))
- Merge pull request #94 from wilsonborba/feature/annotations-voice-transcription

Forward authenticated Annotations voice transcription ([`aa66a37`](https://github.com/wilsonborba/api_for_apps/commit/aa66a37ffd2a08e279110096240ae82a65375f6f))

### Miscellaneous Tasks

- *(gitflow)* Synchronize development with v1.13.0 ([`fbf4d52`](https://github.com/wilsonborba/api_for_apps/commit/fbf4d525eda245316e134ed9bf0cf87acfe4a130))
- *(gitflow)* Synchronize feature line with v1.13.0 ([`f05237c`](https://github.com/wilsonborba/api_for_apps/commit/f05237c837e8a6a82d166d40620ae9201241ad98))
- *(gitflow)* Promote feature/main to development for v1.14.0 ([`28463f4`](https://github.com/wilsonborba/api_for_apps/commit/28463f460164ded8b399e2badf3f41f8593554ca))
- *(release)* Publish v1.14.0 ([`3d0bd0a`](https://github.com/wilsonborba/api_for_apps/commit/3d0bd0a4318b5c1868873a3b7e739003b52d3441))
## [1.13.0] - 2026-12-19

### Features

- *(version)* Add Rule 29 gateway /version and public app /version allowlists ([`56acaa0`](https://github.com/wilsonborba/api_for_apps/commit/56acaa05750e5d4c326b4f050531cc20e084107f))

### Other Changes

- Merge pull request #92 from wilsonborba/feat/rule29-version-endpoints

feat(version): add Rule 29 gateway /version and public app /version allowlists ([`7b322e2`](https://github.com/wilsonborba/api_for_apps/commit/7b322e2526a11dc81f98199243c1ebf703180879))

### Miscellaneous Tasks

- *(gitflow)* Synchronize development with v1.12.0 ([`de97600`](https://github.com/wilsonborba/api_for_apps/commit/de97600bf15546db60a377fc661c9cadbbfe224d))
- *(gitflow)* Synchronize feature line with v1.12.0 ([`8684bb1`](https://github.com/wilsonborba/api_for_apps/commit/8684bb1062c2373e8de4f6fd4c4f9d3a32b9c53c))
- *(gitflow)* Promote feature/main to development for v1.13.0 ([`0b15f98`](https://github.com/wilsonborba/api_for_apps/commit/0b15f98ce5bda1f06b97173b6e3d40bb1c542d20))
- *(release)* Publish v1.13.0 ([`580260f`](https://github.com/wilsonborba/api_for_apps/commit/580260f1f7d1532243a47461a636899b3290309f))
## [1.12.0] - 2026-12-19

### Features

- *(downloads)* Resolve Cortex releases dynamically and proxy app Apple downloads ([`28b5438`](https://github.com/wilsonborba/api_for_apps/commit/28b5438c1d78380da3db06a6e0c4eafd3420aac9))

### Other Changes

- Merge pull request #91 from wilsonborba/feat/dynamic-release-downloads

feat(downloads): resolve Cortex releases dynamically and proxy app Apple downloads ([`f9dc45b`](https://github.com/wilsonborba/api_for_apps/commit/f9dc45b6e883fd04b7ee8ce9974faa2311fcb63c))

### Miscellaneous Tasks

- *(gitflow)* Synchronize development with v1.11.1 ([`c8419b9`](https://github.com/wilsonborba/api_for_apps/commit/c8419b91e25a2b9bb4f942b3d8327d9375ae7587))
- *(gitflow)* Synchronize feature line with v1.11.1 ([`e0a44a1`](https://github.com/wilsonborba/api_for_apps/commit/e0a44a1e18dfcb6fea290b7a5728db243d62b77a))
- *(gitflow)* Promote feature/main to development for v1.12.0 ([`85d44b4`](https://github.com/wilsonborba/api_for_apps/commit/85d44b42a5a13487e4930fe0eec7010858986630))
- *(release)* Publish v1.12.0 ([`f5afd9f`](https://github.com/wilsonborba/api_for_apps/commit/f5afd9f081d553dfd189eaf5208a102835f2661a))
## [1.11.1] - 2026-12-19

### Bug Fixes

- *(docs)* Resolve nested repository under grouping directory in runtime scan ([`ae3f852`](https://github.com/wilsonborba/api_for_apps/commit/ae3f8529f01355fcbc1a22d9435f728adcfeda7b))

### Other Changes

- Merge pull request #90 from wilsonborba/fix/reports-grouping-dir-scan

fix(docs): resolve nested repository under grouping directory in runtime scan ([`bf2d7aa`](https://github.com/wilsonborba/api_for_apps/commit/bf2d7aaad76296adde633179c91a092233fd7b45))

### Miscellaneous Tasks

- *(gitflow)* Synchronize development with v1.11.0 ([`e582145`](https://github.com/wilsonborba/api_for_apps/commit/e582145f1ba0d16df57ab99c8d3802bf66c14156))
- *(gitflow)* Synchronize feature line with v1.11.0 ([`f0b2fae`](https://github.com/wilsonborba/api_for_apps/commit/f0b2fae46a09de5a1173b5b74a4c83f7b4723668))
- *(gitflow)* Promote feature/main to development for v1.11.1 ([`a5ff4ec`](https://github.com/wilsonborba/api_for_apps/commit/a5ff4ec1ec2e771a282a68612f67ac2234d8b418))
- *(release)* Publish v1.11.1 ([`754bce0`](https://github.com/wilsonborba/api_for_apps/commit/754bce01d2b253814d2e9ac98df64ce44adfc496))
## [1.11.0] - 2026-12-19

### Other Changes

- Merge pull request #89 from wilsonborba/feature/88-remove-me-routes

refactor(api): remove /me/ operational routes and add optional-auth proxy rules ([`fa01346`](https://github.com/wilsonborba/api_for_apps/commit/fa013464522e53b4093943be63101376ffd2be62))

### Refactor

- *(api)* Remove /me/ operational routes and add optional-auth proxy rules ([`96c2f20`](https://github.com/wilsonborba/api_for_apps/commit/96c2f20571c4e6c638ba70620f67e4da0b8e49e7))

### Miscellaneous Tasks

- *(gitflow)* Synchronize development with v1.10.0 ([`6cdae34`](https://github.com/wilsonborba/api_for_apps/commit/6cdae3468b49c4ba10c25a7e93da709a39ab8cd7))
- *(gitflow)* Synchronize feature line with v1.10.0 ([`1eafa6d`](https://github.com/wilsonborba/api_for_apps/commit/1eafa6d28694d9dde024aa32ef8be9e7c01fb05b))
- *(gitflow)* Promote feature/main to development for v1.11.0 ([`311c661`](https://github.com/wilsonborba/api_for_apps/commit/311c661d35784feddfaf38172eccc2808b498f35))
- *(release)* Publish v1.11.0 ([`847252c`](https://github.com/wilsonborba/api_for_apps/commit/847252c06fb1ecbaf440b1c83a8b59233e5574af))
## [1.10.0] - 2026-12-19

### Bug Fixes

- *(autodroid)* Align OpenAPI service const, typed schemas, logs limit param, and CSRF 403 ([`b080b73`](https://github.com/wilsonborba/api_for_apps/commit/b080b7341d7c29e9755322db94532e5979c42224))

### Other Changes

- Merge pull request #87 from wilsonborba/feature/86-autodroid-openapi-gateway-fixes

fix(autodroid): align OpenAPI service const, typed schemas, logs limit param, and CSRF 403 ([`b034eb5`](https://github.com/wilsonborba/api_for_apps/commit/b034eb5093d1e7d153c63eebf3bce51d2d460637))

### Miscellaneous Tasks

- *(gitflow)* Synchronize development with v1.9.0 ([`2d014f3`](https://github.com/wilsonborba/api_for_apps/commit/2d014f347a69782d67728fac8473c7507e3bf467))
- *(gitflow)* Synchronize feature line with v1.9.0 ([`828b2ab`](https://github.com/wilsonborba/api_for_apps/commit/828b2ab40271f6e9d5b000122892e4cff02e687c))
- *(gitflow)* Promote feature/main to development for v1.10.0 ([`e4074aa`](https://github.com/wilsonborba/api_for_apps/commit/e4074aa46ed91e64deae8cdb04ef9c734b9a6020))
- *(release)* Publish v1.10.0 ([`4873e75`](https://github.com/wilsonborba/api_for_apps/commit/4873e75ca700c4ef525f7e3f16c872526a88debe))
## [1.9.0] - 2026-12-19

### Features

- *(autodroid)* Register v2 gateway boundary, logs SSE, and OpenAPI docs ([`c53046c`](https://github.com/wilsonborba/api_for_apps/commit/c53046c1050ce786a0d23f08f3c9d400ccd9bb21))

### Other Changes

- Merge pull request #85 from wilsonborba/feature/84-autodroid-v2-gateway

feat(autodroid): register v2 gateway boundary, logs SSE, and OpenAPI docs ([`fccf025`](https://github.com/wilsonborba/api_for_apps/commit/fccf0259de4f2e3112ec8ad7c6e409d75cff81e2))

### Miscellaneous Tasks

- *(gitflow)* Synchronize development with v1.8.0 ([`d6ebb45`](https://github.com/wilsonborba/api_for_apps/commit/d6ebb455b5906794fd44e6c4675f1bbf702270cc))
- *(gitflow)* Synchronize feature line with v1.8.0 ([`8ff1563`](https://github.com/wilsonborba/api_for_apps/commit/8ff15630e80ba7f1a63d8fcced5eeda7936bada1))
- *(gitflow)* Promote feature/main to development for v1.9.0 ([`efb7ed2`](https://github.com/wilsonborba/api_for_apps/commit/efb7ed22773f3d8646dd001639791304d2bc88a1))
- *(release)* Publish v1.9.0 ([`44a56cd`](https://github.com/wilsonborba/api_for_apps/commit/44a56cd60ab231ff293b8d09b44d948157a4e664))
## [1.8.0] - 2026-12-15

### Features

- *(downloads)* Serve verified fixed Apple and CLI release files ([`194f25f`](https://github.com/wilsonborba/api_for_apps/commit/194f25fd160a8ae8027cc238b1bf5310f5645387))

### Miscellaneous Tasks

- *(gitflow)* Synchronize development with v1.7.0 ([`5009f68`](https://github.com/wilsonborba/api_for_apps/commit/5009f685564d9a8d5f1a56a9c79264873f120abc))
- *(gitflow)* Synchronize feature line with v1.7.0 ([`3f0cee7`](https://github.com/wilsonborba/api_for_apps/commit/3f0cee7e3c6ecbdd6b7f024b453d435dbe847210))
- *(gitflow)* Integrate verified public release downloads ([`dc609c0`](https://github.com/wilsonborba/api_for_apps/commit/dc609c06530bf586e87ad93424b60aef7512adf7))
- *(gitflow)* Consolidate reviewed Apple changes ([`e06b499`](https://github.com/wilsonborba/api_for_apps/commit/e06b499b78e8b36ea2c38659c1631ce894db3f13))
- *(gitflow)* Integrate Apple support ([`3a921a0`](https://github.com/wilsonborba/api_for_apps/commit/3a921a06ac4716b0585b8da799ad1491b7cfce1e))
- *(gitflow)* Promote v1.8.0 ([`ddfab4c`](https://github.com/wilsonborba/api_for_apps/commit/ddfab4c6cd9797264b809b098d2188e51a3b0c30))
- *(release)* Publish v1.8.0 ([`86f804e`](https://github.com/wilsonborba/api_for_apps/commit/86f804e980631bbe721722c87bc1e15785186649))
## [1.7.0] - 2026-12-15

### Features

- Bound Apple native authentication and public download routes ([`883d4e2`](https://github.com/wilsonborba/api_for_apps/commit/883d4e27b5305c786eca6d1b0b33806e2def7f71))
- Document verified Apple release channel boundaries ([`0261308`](https://github.com/wilsonborba/api_for_apps/commit/0261308be7cea798373651c6fe00ae2f4d1c9400))
- Expose Cortex running version as read-only metadata ([`22a90bd`](https://github.com/wilsonborba/api_for_apps/commit/22a90bd2c2ebc677dbae5126ab18fc5db6dab5cf))

### Bug Fixes

- Compile telemetry test helpers only for tests ([`4bef1a4`](https://github.com/wilsonborba/api_for_apps/commit/4bef1a40c1bc38a0d7dd56555686403e9f98e555))

### Miscellaneous Tasks

- *(gitflow)* Synchronize development with 1.6.5 ([`9b82329`](https://github.com/wilsonborba/api_for_apps/commit/9b82329b197f420a0c86d004300c2fe7a8e83248))
- *(gitflow)* Synchronize feature line with 1.6.5 ([`1fb883a`](https://github.com/wilsonborba/api_for_apps/commit/1fb883a1b457fe8777650bebf84b76c06b6ec896))
- Prepare gateway 1.7.0 Apple channel release ([`1f09d99`](https://github.com/wilsonborba/api_for_apps/commit/1f09d99b6648fbcc963d3208426dccaea1875d81))
- *(gitflow)* Consolidate reviewed Apple changes ([`a31ea76`](https://github.com/wilsonborba/api_for_apps/commit/a31ea76a092ddd7c69af050a514f6d319a035700))
- *(gitflow)* Integrate Apple support ([`9e81154`](https://github.com/wilsonborba/api_for_apps/commit/9e811549d740ef52ac824e0828a49fe65a72c05c))
- *(gitflow)* Promote v1.7.0 ([`64c6af8`](https://github.com/wilsonborba/api_for_apps/commit/64c6af89e54ced8082f8c319a1f31e5b26e42b7c))
- *(release)* Publish v1.7.0 ([`002fa73`](https://github.com/wilsonborba/api_for_apps/commit/002fa73db95c8ebf4e9e32348168e2a89904a97c))
## [1.6.5] - 2026-12-13

### Bug Fixes

- *(auth)* Match csrf cookie expiry to session ttl and recover missing csrf on user info ([`392b503`](https://github.com/wilsonborba/api_for_apps/commit/392b503d47fc2f6ba1fcb5f7f55d0e012cff948e))

### Miscellaneous Tasks

- *(gitflow)* Synchronize development with 1.6.4 ([`922c044`](https://github.com/wilsonborba/api_for_apps/commit/922c044753d4ba7266161a7f3387c4d24ad6092e))
- *(gitflow)* Synchronize feature line with 1.6.4 ([`bd42463`](https://github.com/wilsonborba/api_for_apps/commit/bd424638052fc4fdae3f800f270ecbcbb3df34d1))
- *(gitflow)* Integrate csrf cookie session parity fix ([`0e9da4d`](https://github.com/wilsonborba/api_for_apps/commit/0e9da4d99ca2d9c7b7150be34980cefc225534d1))
- *(gitflow)* Promote csrf cookie session parity fix ([`8df8987`](https://github.com/wilsonborba/api_for_apps/commit/8df89879a9dd1e20d4831df851fbbe3057d059d8))
- *(gitflow)* Promote gateway v1.6.5 ([`f1ee08c`](https://github.com/wilsonborba/api_for_apps/commit/f1ee08ce85e9b1c2a088b88381f27206a20086cc))
- *(release)* Gateway 1.6.5 ([`d106753`](https://github.com/wilsonborba/api_for_apps/commit/d1067537133c6eaa764aaf0ecb45cbda1bf62201))
## [1.6.4] - 2026-12-13

### Bug Fixes

- *(deploy)* Preserve committed OpenAPI contract and bound Cargo build jobs ([`5a9c3a6`](https://github.com/wilsonborba/api_for_apps/commit/5a9c3a6c077d8157889c05e309aaf3230f0db64b))

### Refactor

- *(repo)* Remove tracked docs and relocate tools to scripts and tests ([`533ff3b`](https://github.com/wilsonborba/api_for_apps/commit/533ff3ba8e69db953c1e8be27ae5fb76c41e76cb))

### Miscellaneous Tasks

- *(gitflow)* Synchronize development with 1.6.3 ([`dff295f`](https://github.com/wilsonborba/api_for_apps/commit/dff295f79f0b32c19d8daab2dd3598a349eefdc8))
- *(gitflow)* Synchronize feature line with 1.6.3 ([`a52cf0e`](https://github.com/wilsonborba/api_for_apps/commit/a52cf0e4599e4df7cbdd3060c8b923bd4f426f4c))
- *(gitflow)* Integrate docs and tools cleanup ([`c00e4e8`](https://github.com/wilsonborba/api_for_apps/commit/c00e4e81cc8a3bffb4e7c712249c977be360b947))
- *(gitflow)* Promote docs and tools cleanup ([`62f1d0b`](https://github.com/wilsonborba/api_for_apps/commit/62f1d0beb7fba73d6fbf06e05ea9363114ed5a30))
- *(git)* Ignore local .cache directory ([`afcc00d`](https://github.com/wilsonborba/api_for_apps/commit/afcc00d62baf7ebc2daa9f76dd77d3d7b112b8b9))
- *(gitflow)* Integrate .cache gitignore rule ([`99a4604`](https://github.com/wilsonborba/api_for_apps/commit/99a46049e1d689089cc2a2596f8ee9a272abbbe9))
- *(gitflow)* Promote .cache gitignore rule ([`f346f01`](https://github.com/wilsonborba/api_for_apps/commit/f346f0194b6bc48eeb4c02ca6fa6d07f03c45fba))
- *(gitflow)* Integrate install_service release build fix ([`9e82496`](https://github.com/wilsonborba/api_for_apps/commit/9e82496e775412979ee5f0fd7da8b92f193ae6e1))
- *(gitflow)* Promote install_service release build fix ([`0ddfdc7`](https://github.com/wilsonborba/api_for_apps/commit/0ddfdc7e57532f4ea3c4e06142cd5c99afbfc2f6))
- *(gitflow)* Promote gateway v1.6.4 ([`d7e6500`](https://github.com/wilsonborba/api_for_apps/commit/d7e65009075dcb1cfb0244ddb6ae31587b027075))
- *(release)* Gateway 1.6.4 ([`22f6299`](https://github.com/wilsonborba/api_for_apps/commit/22f62994e72ab5a3e1338f1aa3981769acc22ddb))
## [1.6.3] - 2026-12-12

### Other Changes

- Merge pull request #80 from wilsonborba/docs/67-certifications-lifecycle-220

docs(certifications): publish lifecycle and consent contracts ([`292c27d`](https://github.com/wilsonborba/api_for_apps/commit/292c27d9f9f72da0f6d1ecfd0d816241e825fcb5))
- Merge pull request #81 from wilsonborba/chore/67-lifecycle-docs-163

chore(release): prepare gateway v1.6.3 ([`32fddd3`](https://github.com/wilsonborba/api_for_apps/commit/32fddd328bc4e3e5113ef4075c60f1b50bd74d48))

### Documentation

- *(certifications)* Describe draft lifecycle and explicit key consent ([`2c27a38`](https://github.com/wilsonborba/api_for_apps/commit/2c27a38342f0f772b2a6465468bca74b511b66d8))

### Miscellaneous Tasks

- *(gitflow)* Synchronize release line with v1.6.2 ([`ce79c53`](https://github.com/wilsonborba/api_for_apps/commit/ce79c53bb534daaa7dd1c004eb06831a931340ef))
- *(gitflow)* Synchronize development with v1.6.2 ([`e9003ce`](https://github.com/wilsonborba/api_for_apps/commit/e9003ce14eec38086e8b1e6ce28924f991eb372f))
- *(gitflow)* Synchronize feature line with v1.6.2 ([`2d77e48`](https://github.com/wilsonborba/api_for_apps/commit/2d77e485f14da21f55a2139c868901c3d89d040e))
- *(gitflow)* Promote reviewed gateway 1.6.3 ([`986d8ec`](https://github.com/wilsonborba/api_for_apps/commit/986d8ec64f9d4093732f3a1806261c1673624983))
- *(release)* Gateway 1.6.3 ([`58972ef`](https://github.com/wilsonborba/api_for_apps/commit/58972efad153bfdc942c02f17821fc20e576e683))
## [1.6.2] - 2026-12-12

### Documentation

- Document owner attempt certificate read and exact outcomes ([`82147d5`](https://github.com/wilsonborba/api_for_apps/commit/82147d5e1d72ba158778200ccbaeb79cb4fd0cc3))

### Miscellaneous Tasks

- *(gitflow)* Synchronize gateway v1.6.1 into release/main ([`6182c33`](https://github.com/wilsonborba/api_for_apps/commit/6182c33d33b928b9b22b6fce2cb526935d51fe7c))
- *(gitflow)* Synchronize gateway v1.6.1 into development ([`d674df3`](https://github.com/wilsonborba/api_for_apps/commit/d674df38f3af57f29c44362133b7be856604b237))
- *(gitflow)* Synchronize gateway v1.6.1 into feature/main ([`389b71e`](https://github.com/wilsonborba/api_for_apps/commit/389b71e69d92cfca9130a8bff8f0f28bf09446e8))
- *(gitflow)* Integrate attempt certificate read contract ([`5b62fb1`](https://github.com/wilsonborba/api_for_apps/commit/5b62fb16e05c1e4b95f7ddc33843356bc9b02a6d))
- *(gitflow)* Promote owner certificate API contract ([`b6ac941`](https://github.com/wilsonborba/api_for_apps/commit/b6ac941c231e08c779b96da1eb3d2ed6075251f7))
- *(release)* Promote gateway v1.6.2 to main ([`1ffb512`](https://github.com/wilsonborba/api_for_apps/commit/1ffb512c3bfc9ee88852d26e88baa1e5eb404461))
## [1.6.1] - 2026-12-12

### Bug Fixes

- *(docs)* Expose owner earned certificate collection contract (#67) ([`18c1935`](https://github.com/wilsonborba/api_for_apps/commit/18c1935fe80541a3b3c0d570bd4a6dc8d4254900))

### Miscellaneous Tasks

- *(gitflow)* Synchronize gateway v1.6.0 into release/main ([`b67a04a`](https://github.com/wilsonborba/api_for_apps/commit/b67a04ae85a6b6b03524eef33ef73ddfa100dc0f))
- *(gitflow)* Synchronize gateway v1.6.0 into development ([`ee22348`](https://github.com/wilsonborba/api_for_apps/commit/ee22348ed1f1b47838726eb11a14f19a58c0a5a8))
- *(gitflow)* Synchronize gateway v1.6.0 into feature/main ([`47d398a`](https://github.com/wilsonborba/api_for_apps/commit/47d398aa45208d39146465845252ab4ad0b38bf6))
- *(gitflow)* Integrate reviewed Certifications certificate collection contract ([`a32815d`](https://github.com/wilsonborba/api_for_apps/commit/a32815d38fe98b663ecfdc075db8788c587eb57a))
- *(gitflow)* Promote Certifications collection contract ([`3b118a3`](https://github.com/wilsonborba/api_for_apps/commit/3b118a3b4f05bba5682ecf2d895c102e5f049b54))
- *(release)* Promote gateway v1.6.1 to main ([`e39109e`](https://github.com/wilsonborba/api_for_apps/commit/e39109e3c422194deee78e0498e4662d3924561b))
## [1.6.0] - 2026-12-12

### Features

- *(certifications)* Register native clients and public app downloads ([`92a7c86`](https://github.com/wilsonborba/api_for_apps/commit/92a7c8669380d2cdd455b480b1eaf6c8822da881))
- *(reports)* Proxy render jobs through verified user sessions ([`3355849`](https://github.com/wilsonborba/api_for_apps/commit/33558490df3e4d4eec5d4c201bc753ca98a560d2))

### Bug Fixes

- *(reports)* Reject ambiguous render job proxy paths ([`47ad45b`](https://github.com/wilsonborba/api_for_apps/commit/47ad45bab9d84f275aeb86d6e3de3bfcb5d663ed))

### Refactor

- *(proxy)* Simplify the protected-header filter ([`33419c7`](https://github.com/wilsonborba/api_for_apps/commit/33419c7645d88ef97d5cec79b3b08246aafc0fed))

### Documentation

- *(reports)* Bind the final user-render contract source ([`802ac9e`](https://github.com/wilsonborba/api_for_apps/commit/802ac9e9777a2b289d23eac8ceb6b7f2fef033fe))

### Miscellaneous Tasks

- *(gitflow)* Back-merge v1.5.7 into development ([`bd228db`](https://github.com/wilsonborba/api_for_apps/commit/bd228dbef7105b58bf2ba886e7c00a4239823cf4))
- *(gitflow)* Back-merge v1.5.7 into feature/main ([`304fc88`](https://github.com/wilsonborba/api_for_apps/commit/304fc884921d5e4d140fa96ae23d35114edf2638))
- *(changelog)* Record the final proxy safeguards ([`69c3b1d`](https://github.com/wilsonborba/api_for_apps/commit/69c3b1dde5337412c518ae0795a84ebd0ec29d44))
- *(gitflow)* Integrate Certifications delivery and owner-scoped Reports (#78) ([`f584a2b`](https://github.com/wilsonborba/api_for_apps/commit/f584a2b37ac7b249b05aa2385ea956cf53d987ab))
- *(gitflow)* Promote reviewed gateway routes into development ([`5271aa4`](https://github.com/wilsonborba/api_for_apps/commit/5271aa4c34abbb16cdc9f00c94f1217d2c931051))
- *(release)* Promote gateway v1.6.0 to main ([`49240e3`](https://github.com/wilsonborba/api_for_apps/commit/49240e3408a1c034e031a476b6269cecc316db7e))
## [1.5.7] - 2026-12-12

### Bug Fixes

- *(annotations)* Apply 3000s upstream timeout to Annotations SSE streams ([`d591069`](https://github.com/wilsonborba/api_for_apps/commit/d5910696327bec5d8b8ba37c7c2e40892de87f1b))

### Other Changes

- Merge branch 'fix/annotations-sse-timeout' into feature/main ([`5be5da0`](https://github.com/wilsonborba/api_for_apps/commit/5be5da09efbc5258443a43a2c17c0d340cd46ed2))
- Promote Gateway v1.5.7 ([`6c8e89d`](https://github.com/wilsonborba/api_for_apps/commit/6c8e89d4959c314d4fb448c8289989a04d33328c))
- Merge branch 'release/v1.5.7' into main ([`dcc146a`](https://github.com/wilsonborba/api_for_apps/commit/dcc146ae1b4494badbbb9f7d60ccc5b1fdc8dce6))

### Miscellaneous Tasks

- *(gitflow)* Back-merge v1.5.6 into development ([`cbfa7ac`](https://github.com/wilsonborba/api_for_apps/commit/cbfa7acfa06916182704a257cf5c708c5f53a28e))
## [1.5.6] - 2026-12-10

### Other Changes

- Expose conservative telemetry retry timing to allowed browsers ([`5ea4c07`](https://github.com/wilsonborba/api_for_apps/commit/5ea4c078a5b7ea9c01b04277a4e0154543f408da))
- Integrate Gateway v1.5.6 ([`385d0db`](https://github.com/wilsonborba/api_for_apps/commit/385d0db7cb57b8c580564f0d85f6f31c313aca1a))
- Promote Gateway v1.5.6 ([`75cbf01`](https://github.com/wilsonborba/api_for_apps/commit/75cbf015e6cacbf4e94258636738d35832aceedc))

### Miscellaneous Tasks

- *(gitflow)* Back-merge v1.5.5 into development ([`34550b2`](https://github.com/wilsonborba/api_for_apps/commit/34550b2f6abab9c0c8de1f9858d0c09c9247d07c))
## [1.5.5] - 2026-12-10

### Other Changes

- Hide unverified internal connector addresses from visitor history ([`d8b30dd`](https://github.com/wilsonborba/api_for_apps/commit/d8b30dd9cdf8ba558ec1ff6fdcd09a9383f39513))
- Integrate Gateway v1.5.5 ([`85b3453`](https://github.com/wilsonborba/api_for_apps/commit/85b3453d4dfdca0eff6ba01098873a4483226291))
- Promote Gateway v1.5.5 ([`3247321`](https://github.com/wilsonborba/api_for_apps/commit/3247321dd3a4c22b6c561c95c6340eb61005726f))

### Miscellaneous Tasks

- *(gitflow)* Back-merge v1.5.4 into development ([`19f32e7`](https://github.com/wilsonborba/api_for_apps/commit/19f32e7f14fc265409b5163acd61b5234e307d50))
## [1.5.4] - 2026-12-10

### Bug Fixes

- *(release)* Align embedded gateway version and private visit receipt ([`42ababf`](https://github.com/wilsonborba/api_for_apps/commit/42ababfa2e48fde23a29132bb8cd4b1113925175))

### Other Changes

- Integrate Gateway v1.5.4 ([`2c28cce`](https://github.com/wilsonborba/api_for_apps/commit/2c28ccef89be76b9a56041fb70c6accb6b396226))
- Promote Gateway v1.5.4 ([`77e1518`](https://github.com/wilsonborba/api_for_apps/commit/77e15186f1822c2a9da2c6666a3364f3f86169f9))

### Miscellaneous Tasks

- *(gitflow)* Back-merge v1.5.3 into development ([`ee9418a`](https://github.com/wilsonborba/api_for_apps/commit/ee9418af8fe53095030bc85ca0d0574b0f9c3d9d))
## [1.5.3] - 2026-12-10

### Bug Fixes

- *(instant)* Bind fresh collected views to private room generation ([`19f1812`](https://github.com/wilsonborba/api_for_apps/commit/19f18128d5fb7fdb942131bffad81f4a6622ae7e))

### Other Changes

- Integrate Gateway v1.5.3 ([`1b77abf`](https://github.com/wilsonborba/api_for_apps/commit/1b77abf1dbc4ead4176bdee3537f375d1be44417))
- Promote Gateway v1.5.3 ([`60b619c`](https://github.com/wilsonborba/api_for_apps/commit/60b619c834ae703367e2abe364023228d0915bf5))

### Miscellaneous Tasks

- *(gitflow)* Back-merge v1.5.2 into development ([`e4b04da`](https://github.com/wilsonborba/api_for_apps/commit/e4b04daf4c327e61f6a5ea363a808fe8e0be0a3c))
## [1.5.2] - 2026-12-10

### Features

- *(annotations)* Read existing Instant visitors for verified room creator ([`93692ea`](https://github.com/wilsonborba/api_for_apps/commit/93692eac2fd2dfdd4fd3f136439ff5dd37d23a9b))

### Other Changes

- Sync the remote 1.4.9 synchronize commit into development ([`e19319f`](https://github.com/wilsonborba/api_for_apps/commit/e19319f99af0477ae7f2d9c17680dcbb80a08f6a))
- Sync the remote 1.4.9 synchronize commit into feature/main ([`7c13c4a`](https://github.com/wilsonborba/api_for_apps/commit/7c13c4ab8fb2e46d6403b50e479df01afc840633))
- Integrate Gateway v1.5.2 ([`bd395dc`](https://github.com/wilsonborba/api_for_apps/commit/bd395dcdd853bd93cd6e3ddef535a2c1e685b19c))
- Promote Gateway v1.5.2 ([`9c3121e`](https://github.com/wilsonborba/api_for_apps/commit/9c3121e2af670157143571e459ea8c817d0c9fc5))

### Miscellaneous Tasks

- *(gitflow)* Back-merge v1.5.1 into development ([`6cf0eaf`](https://github.com/wilsonborba/api_for_apps/commit/6cf0eafea573cf5c8582ef031f4d83c4d18b574b))
- *(release)* Synchronize api_for_apps 1.4.9 ([`e2af3bc`](https://github.com/wilsonborba/api_for_apps/commit/e2af3bce78c6ef13f9fd12a549d349ef7389fbc3))
- *(release)* Synchronize api_for_apps 1.4.9 ([`c203d40`](https://github.com/wilsonborba/api_for_apps/commit/c203d40d7f8b647082c46be9d5a6a40d92f539d4))
## [1.5.1] - 2026-12-09

### Bug Fixes

- *(auth)* Accept app_id in the OAuth start contract check (#77) ([`908ab61`](https://github.com/wilsonborba/api_for_apps/commit/908ab613a399374ef7fdabcfd66ef8054996cd3d))

### Other Changes

- Bring the OAuth start app_id fix into development (#77) ([`82e18d1`](https://github.com/wilsonborba/api_for_apps/commit/82e18d12b72c49ca915b5686aa8873c4eb18bfed))
- Release v1.5.1 into main ([`3c9c899`](https://github.com/wilsonborba/api_for_apps/commit/3c9c8990cf567e3f7b71a3b78d9da51ac6c808c9))

### Miscellaneous Tasks

- *(gitflow)* Back-merge v1.5.0 into development ([`3f2bc41`](https://github.com/wilsonborba/api_for_apps/commit/3f2bc4147ba9c4ca475d0640a1ea1c22d494faf6))
- *(release)* V1.5.1 ([`a5cfb04`](https://github.com/wilsonborba/api_for_apps/commit/a5cfb0486d1038f3d77ba95220dbc08b224d4d96))
## [1.5.0] - 2026-12-09

### Bug Fixes

- *(auth)* Read the application as app_id (#76) ([`d2e5104`](https://github.com/wilsonborba/api_for_apps/commit/d2e5104c800c23aae58779925d17822b3fc48da1))

### Other Changes

- Bring the app_id request field into development (#76) ([`5a6b609`](https://github.com/wilsonborba/api_for_apps/commit/5a6b6099fd9eecca03933caadbf2bdd60f6bbf82))
- Release v1.5.0 into main ([`8d50d05`](https://github.com/wilsonborba/api_for_apps/commit/8d50d05289e4ea86e32425b08e68751a1652b6e0))

### Miscellaneous Tasks

- *(release)* V1.5.0 ([`70b39e4`](https://github.com/wilsonborba/api_for_apps/commit/70b39e430b806272783192f28e28044331cf8bd5))
## [1.4.9] - 2026-12-06

### Features

- *(cortex)* Add admin proxy protection for Cortex admin routes ([`a004a29`](https://github.com/wilsonborba/api_for_apps/commit/a004a2975e512c03d0c9a3ecdd20f33937dc5292))

### Miscellaneous Tasks

- *(release)* Synchronize api_for_apps 1.4.8 release ([`903712b`](https://github.com/wilsonborba/api_for_apps/commit/903712b46404a2e2bd985cf57bfaa09fc5820278))
- *(release)* Synchronize api_for_apps 1.4.8 release ([`05f030a`](https://github.com/wilsonborba/api_for_apps/commit/05f030a3395227aebb01c67600b732f3e202cebe))
- *(release)* Synchronize api_for_apps 1.4.8 release ([`2ca020e`](https://github.com/wilsonborba/api_for_apps/commit/2ca020e58d79fdc08ace0599d80b634cb4ee7342))
- *(release)* Promote api_for_apps 1.4.9 to feature/main ([`d6d71c4`](https://github.com/wilsonborba/api_for_apps/commit/d6d71c4f2e44cf2aeb9bc36a272cde17f9fe4a03))
- *(release)* Promote api_for_apps 1.4.9 to development ([`cb68a8c`](https://github.com/wilsonborba/api_for_apps/commit/cb68a8ce862d56dd6434bbaa0d3df41975bd73a9))
- *(release)* Promote api_for_apps 1.4.9 to release/main ([`b11883f`](https://github.com/wilsonborba/api_for_apps/commit/b11883fca78a25ff6ed86f6b66812c6cfac931ac))
- *(release)* Promote api_for_apps 1.4.9 to main ([`09816e4`](https://github.com/wilsonborba/api_for_apps/commit/09816e4f2f638fe12f5ba37339de935303626626))
## [1.4.8] - 2026-12-06

### Bug Fixes

- *(support)* Isolate FSM attachments by application ([`8ba805b`](https://github.com/wilsonborba/api_for_apps/commit/8ba805b42ec2542fec39369c6ca9eedce3304c45))

### Miscellaneous Tasks

- *(release)* Synchronize api_for_apps 1.4.7 release ([`34b5ac3`](https://github.com/wilsonborba/api_for_apps/commit/34b5ac3ee377b36c2ff849e123ee7477b59d3d53))
- *(release)* Synchronize api_for_apps 1.4.7 release ([`facaeee`](https://github.com/wilsonborba/api_for_apps/commit/facaeee321f2352be5fedd5360c8199ca91c0fc5))
- *(release)* Integrate Support namespace for 1.4.8 on feature/main ([`3e91fd1`](https://github.com/wilsonborba/api_for_apps/commit/3e91fd1b53d00cf7434cc215865b0737f49bf80c))
- *(release)* Integrate Support namespace for 1.4.8 on development ([`fd05b8c`](https://github.com/wilsonborba/api_for_apps/commit/fd05b8c912263964557037607e6d9cefa76ee677))
- *(release)* Integrate Support namespace for 1.4.8 on release/main ([`c3b76c2`](https://github.com/wilsonborba/api_for_apps/commit/c3b76c24f832af74b4c773347838660090fdac34))
- *(release)* Integrate Support namespace for 1.4.8 on main ([`c8e5727`](https://github.com/wilsonborba/api_for_apps/commit/c8e57271e4f00f40a565730d288a7ea0d1db0bb5))
## [1.4.7] - 2026-12-05

### Bug Fixes

- *(release)* Integrate api_for_apps 1.4.7 ([`98d5ecf`](https://github.com/wilsonborba/api_for_apps/commit/98d5ecf93ec3279294159f5690965734f3809f5f))

### Documentation

- Publish Cortex remote transcript contract ([`2695c65`](https://github.com/wilsonborba/api_for_apps/commit/2695c650bef78fb95fa99fb77345472b34bde5c4))

### Miscellaneous Tasks

- *(release)* Synchronize api_for_apps 1.4.6 release ([`4573b8a`](https://github.com/wilsonborba/api_for_apps/commit/4573b8a140684c5bc9a6962ec520404a947a4f55))
- *(release)* Synchronize api_for_apps 1.4.6 release ([`ed76597`](https://github.com/wilsonborba/api_for_apps/commit/ed76597cbbc2cc5434e94b16f11b08eb2f84da27))
- *(release)* Validate api_for_apps 1.4.7 ([`c5c13b6`](https://github.com/wilsonborba/api_for_apps/commit/c5c13b6ab9f453f6fe515b1557a3d9b50bb01610))
- *(release)* Stage api_for_apps 1.4.7 ([`80b9d8f`](https://github.com/wilsonborba/api_for_apps/commit/80b9d8f5b7ffc2ed1c8a50a89499df07838b75df))
- *(release)* Release api_for_apps v1.4.7 ([`772c702`](https://github.com/wilsonborba/api_for_apps/commit/772c7024ccfa3a8c58d8e0222ef55b98b12bb018))
## [1.4.6] - 2026-12-05

### Bug Fixes

- *(release)* Integrate api_for_apps 1.4.6 ([`563a9b2`](https://github.com/wilsonborba/api_for_apps/commit/563a9b2b5482150e99ae9ce9a1104980f4149dbd))

### Documentation

- *(cortex)* Document CLI chat origin ([`0155a20`](https://github.com/wilsonborba/api_for_apps/commit/0155a2055001b0af5cb5841e8ca0ccc07fdb043e))
- *(cortex)* Publish enum defaults ([`d594f7e`](https://github.com/wilsonborba/api_for_apps/commit/d594f7e9d6cdb8e7be561bb9d8f5821df3c1937b))
- *(release)* Record gateway 1.4.6 notes ([`b5b11b3`](https://github.com/wilsonborba/api_for_apps/commit/b5b11b3901a7a9cb16e974fa498120a08a8e5f45))
- *(cortex)* Clarify omitted history origin ([`107f778`](https://github.com/wilsonborba/api_for_apps/commit/107f7787b420e0f4984279b5abaf5f44e8bf8312))
- *(release)* Refresh 1.4.6 notes ([`c6c8857`](https://github.com/wilsonborba/api_for_apps/commit/c6c88579a9ae2d0f363500c36998257cab7c53c8))

### Miscellaneous Tasks

- *(release)* Synchronize api_for_apps 1.4.5 release ([`e46f809`](https://github.com/wilsonborba/api_for_apps/commit/e46f809ecd3b9413aa456cc9f6e68833e39f6404))
- *(release)* Synchronize api_for_apps 1.4.5 release ([`5e922ed`](https://github.com/wilsonborba/api_for_apps/commit/5e922edfb47e274760034dc118e35f6cb7015074))
- *(release)* Validate api_for_apps 1.4.6 ([`a664cf7`](https://github.com/wilsonborba/api_for_apps/commit/a664cf76a8db05e051615096b67035cff6741110))
- *(release)* Stage api_for_apps 1.4.6 ([`23f00b7`](https://github.com/wilsonborba/api_for_apps/commit/23f00b7f0988b3d85c5d517bb66e448e6cf5bbd2))
- *(release)* Release api_for_apps v1.4.6 ([`1b03d66`](https://github.com/wilsonborba/api_for_apps/commit/1b03d667b48a2297a4765ceb629a8c71c58eccc6))
## [1.4.5] - 2026-12-05

### Bug Fixes

- *(release)* Integrate api_for_apps 1.4.5 ([`4217c8e`](https://github.com/wilsonborba/api_for_apps/commit/4217c8efc318dfe0191355b84b4b72b1d5210fc7))

### Documentation

- *(cortex)* Describe voice and remote CLI payloads ([`6b73cab`](https://github.com/wilsonborba/api_for_apps/commit/6b73cabd5ae57bfa662aecfe87e99450e67ddb66))
- *(cortex)* Preserve remote event payload contracts ([`998bae6`](https://github.com/wilsonborba/api_for_apps/commit/998bae6b556a251a0655d8a9aaf594a8bf98def7))
- *(release)* Update gateway OpenAPI version ([`45a5f0a`](https://github.com/wilsonborba/api_for_apps/commit/45a5f0a3fd34c2e144034f2805e62b5840e64dd3))

### Miscellaneous Tasks

- *(release)* Synchronize gateway 1.4.4 release ([`2258739`](https://github.com/wilsonborba/api_for_apps/commit/2258739399c460bb44e5adacfe20fbcc5608ca02))
- *(release)* Synchronize gateway 1.4.4 release ([`2545092`](https://github.com/wilsonborba/api_for_apps/commit/254509253792df919119c9c04fa97286bc0bc0fc))
- *(release)* Validate api_for_apps 1.4.5 ([`7d14bca`](https://github.com/wilsonborba/api_for_apps/commit/7d14bca05a672594c391476bc7b347e8f0e56a10))
- *(release)* Stage api_for_apps 1.4.5 ([`bf325ae`](https://github.com/wilsonborba/api_for_apps/commit/bf325ae3aa79583c00c2dc6ecb67b0b8727829f3))
- *(release)* Release api_for_apps v1.4.5 ([`c70bdaf`](https://github.com/wilsonborba/api_for_apps/commit/c70bdaf5196a0d1f9a596b6b34d58804d8b722cc))
## [1.4.4] - 2026-12-05

### Bug Fixes

- *(auth)* Preserve OAuth state through Supabase PKCE redirects ([`49399f3`](https://github.com/wilsonborba/api_for_apps/commit/49399f3d36580474e0343a61a9b7e1c767d042be))
- *(docs)* Synchronize packaged OAuth callback contract and gateway version ([`235f49e`](https://github.com/wilsonborba/api_for_apps/commit/235f49e76e4f7ac13c67a492dc9596174a1babb3))
- *(auth)* Integrate Google OAuth callback state recovery ([`1a66d73`](https://github.com/wilsonborba/api_for_apps/commit/1a66d7333a8b13b99ad8e590da901e82e5c68573))
- *(auth)* Validate gateway 1.4.4 OAuth callback recovery ([`0efce07`](https://github.com/wilsonborba/api_for_apps/commit/0efce07cc6dbdb1cff8bafe173a595a8dff91acd))

### Miscellaneous Tasks

- *(release)* Synchronize gateway 1.4.3 release ([`62c62df`](https://github.com/wilsonborba/api_for_apps/commit/62c62df81c2ea673459e92fa6a3460692b1b1811))
- *(release)* Synchronize gateway 1.4.3 release ([`8c62cdf`](https://github.com/wilsonborba/api_for_apps/commit/8c62cdf6f9bd4472f8ce49437e909199f6893747))
- *(release)* Finalize gateway 1.4.4 release notes ([`147e8a6`](https://github.com/wilsonborba/api_for_apps/commit/147e8a66da778ef32a22e0c12a5d88292250d038))
- *(release)* Integrate gateway 1.4.4 stable release ([`ceb081f`](https://github.com/wilsonborba/api_for_apps/commit/ceb081fc812d3951024ec7460b8366ba8466c1f2))
- *(release)* Release gateway v1.4.4 ([`8bcfdde`](https://github.com/wilsonborba/api_for_apps/commit/8bcfdde9650e00855da0effee7658daaf64dd36e))
## [1.4.3] - 2026-12-05

### Bug Fixes

- *(docs)* Refresh reports producer source inventory ([`9f8c68c`](https://github.com/wilsonborba/api_for_apps/commit/9f8c68c7c23a37704faae5b6df9beadbf97f4fb3))
- *(runtime)* Exclude gateway-owned ops from producer inventory ([`1000f8f`](https://github.com/wilsonborba/api_for_apps/commit/1000f8f66cc9114295b5c0c8fd96f3bea19d8e3b))
- *(docs)* Integrate verified Reports 3.2 producer inventory ([`5a2ddc4`](https://github.com/wilsonborba/api_for_apps/commit/5a2ddc4829dbe1ecad20190a6b3faaba0f96bf42))
- *(docs)* Integrate gateway 1.4.3 ([`ef38845`](https://github.com/wilsonborba/api_for_apps/commit/ef38845d8a55f657e13b98323f0f82a3ca103bf5))

### Miscellaneous Tasks

- *(release)* Synchronize gateway 1.4.2 release ([`79984fa`](https://github.com/wilsonborba/api_for_apps/commit/79984fa16d090199274398f90427e4f9c5415211))
- *(release)* Release gateway v1.4.3 ([`c31a330`](https://github.com/wilsonborba/api_for_apps/commit/c31a330b4098cf35fa08d7ab0152e7e9fc1acd98))
## [1.4.2] - 2026-12-05

### Bug Fixes

- *(docs)* Avoid null routes from unmatched runtime overrides ([`60e9b7d`](https://github.com/wilsonborba/api_for_apps/commit/60e9b7d55ddb3d9d0384bb1691983d1c5bcd0d2a))
- *(docs)* Integrate safe runtime overrides for gateway 1.4.2 ([`a456acd`](https://github.com/wilsonborba/api_for_apps/commit/a456acd60c3a33c07efcb168f3a5958debecec3d))

### Documentation

- *(changelog)* Record gateway 1.4.2 correction ([`78231cc`](https://github.com/wilsonborba/api_for_apps/commit/78231cc46e42f2448e702a45f9e9a488b891010b))

### Miscellaneous Tasks

- *(release)* Synchronize gateway 1.4.1 release metadata ([`08ac09e`](https://github.com/wilsonborba/api_for_apps/commit/08ac09ee0b01c4292a1393c6f8af431f5bb18427))
- *(release)* Integrate gateway 1.4.2 ([`e7187a4`](https://github.com/wilsonborba/api_for_apps/commit/e7187a4831211810705504751246f79478c39c66))
- *(release)* Release gateway v1.4.2 ([`1a965f5`](https://github.com/wilsonborba/api_for_apps/commit/1a965f52bb2d5dc5ea335b22f860fe2574800a84))
## [1.4.1] - 2026-12-05

### Bug Fixes

- *(runtime)* Preserve verified source inventory ([`9841aac`](https://github.com/wilsonborba/api_for_apps/commit/9841aac49ca912cfd3e34559a5a1ad74a9268b29))
- *(docs)* Preserve verified source inventories for gateway 1.4.1 ([`3dad357`](https://github.com/wilsonborba/api_for_apps/commit/3dad35726a9d5d0b82cee1f19f0a446c9c5325d8))

### Documentation

- *(changelog)* Generate gateway 1.4.1 release notes ([`b9c373f`](https://github.com/wilsonborba/api_for_apps/commit/b9c373f06d569e2503b3117f22e1126c9387eff9))

### Miscellaneous Tasks

- *(release)* Synchronize gateway 1.4.0 release ([`a1c7992`](https://github.com/wilsonborba/api_for_apps/commit/a1c79929f87ff292e677834f8b88cd41339c8215))
- *(release)* Integrate gateway 1.4.1 ([`55c8e3c`](https://github.com/wilsonborba/api_for_apps/commit/55c8e3c034ce2e3f28f5809eab25f7e18a1f2de7))
- *(release)* Release gateway v1.4.1 ([`68dc1c5`](https://github.com/wilsonborba/api_for_apps/commit/68dc1c5a29180b792c5a170f7a4f4ece9cbcc19a))
## [1.4.0] - 2026-12-05

### Features

- *(db)* Add the app catalog schema foundation (#57) ([`e1df952`](https://github.com/wilsonborba/api_for_apps/commit/e1df952e0fa6836f58db0f6a7a974adee4c3e41d))
- *(db)* Merge app catalog foundation (#57) ([`8ef3b7c`](https://github.com/wilsonborba/api_for_apps/commit/8ef3b7c1e9086193a72fd2fc6c6ea3e1ffc8db4e))
- *(logs)* Add admin streams and bounded app recording (#58) ([`0ede141`](https://github.com/wilsonborba/api_for_apps/commit/0ede1414a07b92185d115b09412767950b39bd4b))
- *(logs)* Merge protected streams and recording (#58) ([`da48b6b`](https://github.com/wilsonborba/api_for_apps/commit/da48b6b269445faacfa928fdfca53fe51b27af7f))
- *(telemetry)* Store frontend errors and usage in relational appdb tables ([`1503035`](https://github.com/wilsonborba/api_for_apps/commit/1503035431adbf48f2481a3e1d3587e44d10b534))
- *(auth)* Add the installed-app login handoff (#64) ([`e910f69`](https://github.com/wilsonborba/api_for_apps/commit/e910f69291bddd158c5b2cfb03dfd3381e021d40))
- *(auth)* Add purpose-bound browser continuation (#65) ([`d08b3fb`](https://github.com/wilsonborba/api_for_apps/commit/d08b3fb4e85ae6c11f223a9e2862f63580504c57))
- *(plans)* Add normalized central Free plan catalog (#66) ([`2677f5a`](https://github.com/wilsonborba/api_for_apps/commit/2677f5a790f8c176e7f7a3756b9ace2d5e535264))
- *(waitlist)* Add central waitlist and FK-backed support tickets (#57) ([`f591bba`](https://github.com/wilsonborba/api_for_apps/commit/f591bba4acc1ebb8091e15ec747b075fa732af78))
- *(identity)* Forward trusted account display names (#71) ([`61eefe2`](https://github.com/wilsonborba/api_for_apps/commit/61eefe248768436ad42cb36faca16e02501119a0))
- *(annotations)* Expose v2 Annotations gateway routes and update central docs (#73) ([`6d18a32`](https://github.com/wilsonborba/api_for_apps/commit/6d18a32c62786080154d123854b70705f1dd861c))
- *(auth)* Register Annotations browser origin for session exchange (#74) ([`4b165bf`](https://github.com/wilsonborba/api_for_apps/commit/4b165bf816c7f988fb373720b986d245c2049fdb))
- *(proxy)* Allow app release downloads for annotations ([`d5c35e8`](https://github.com/wilsonborba/api_for_apps/commit/d5c35e890b908ca9306d24ca51afc86843e981fe))

### Bug Fixes

- *(logs)* Enforce the saved log read retention window (#58) ([`3d35f30`](https://github.com/wilsonborba/api_for_apps/commit/3d35f30351bb4882c237599e777f6ba9c5b6342a))
- *(logs)* Redact service keys and specify saved log responses (#58) ([`b20730b`](https://github.com/wilsonborba/api_for_apps/commit/b20730b911d4c543d81ded423286688181b2a066))
- *(logs)* Merge complete secret filtering and response contracts (#58) ([`f3eacce`](https://github.com/wilsonborba/api_for_apps/commit/f3eacce289ba06c209570938d437513505efadab))
- *(v2)* Read Cortex v2 logs through SSE (#61) ([`d0e33c2`](https://github.com/wilsonborba/api_for_apps/commit/d0e33c274df2ea1c7f89db79845ef78be5207be2))
- *(v2)* Discover-cortex-rust-contracts (#62) ([`2069756`](https://github.com/wilsonborba/api_for_apps/commit/2069756852e4be316f5ad29ffcca1075e176bec3))
- *(v2)* Refresh-final-contract-source-hashes (#62) ([`8ea29ce`](https://github.com/wilsonborba/api_for_apps/commit/8ea29ce8b4219dae68b16f41bf323a76ee8bb70c))
- *(auth)* Report network refusal and test the Valkey swap path (#64) ([`7a871e3`](https://github.com/wilsonborba/api_for_apps/commit/7a871e3bb62a251ae73478228f81bafa4d8dc663))
- *(support)* Add the ticket user foreign key to the support constraints (#57) ([`13a0f54`](https://github.com/wilsonborba/api_for_apps/commit/13a0f543552772a8a80e7c978f9daea8143bcf69))
- *(auth)* Key the rate limiter by the trusted client IP (#69) ([`fe30aa8`](https://github.com/wilsonborba/api_for_apps/commit/fe30aa8aac5a927589b5f310cec7b060374a5d7b))
- *(auth)* Add trusted login location and handoff cancellation (#64) ([`a73b34b`](https://github.com/wilsonborba/api_for_apps/commit/a73b34b039a5bcd99bb6f56f6205d4e56c17d2aa))
- *(proxy)* Strip client permission identity headers (#72) ([`1008105`](https://github.com/wilsonborba/api_for_apps/commit/10081056e69795d1035abd0537fe3a54903ee45d))
- *(db)* Enforce ticket constraints without legacy cleanup (#68) ([`d3c34c9`](https://github.com/wilsonborba/api_for_apps/commit/d3c34c9705934929debf6a76b0236042ed05dc24))
- *(exchange)* Remove personal network origins from public annotations defaults (#74) ([`c9c028a`](https://github.com/wilsonborba/api_for_apps/commit/c9c028ae6bb3698ba3304dece9d48a3b52dbbaa6))
- *(docs)* Reconcile central gateway contracts, access boundaries, and Cortex/Reports docs (#67) ([`7f73998`](https://github.com/wilsonborba/api_for_apps/commit/7f739984547f12face262f3e22ceacf63e1e9f1d))
- *(docs#67)* Discover rust certifications routes and update registry to sse ([`445784f`](https://github.com/wilsonborba/api_for_apps/commit/445784f6a01acc0d9914d3c81a117260bd623137))
- *(docs#67)* Make default workspace resolve canonical directory when run from cache worktree ([`59d0fb6`](https://github.com/wilsonborba/api_for_apps/commit/59d0fb620861bbbccd97121156f39f6777118363))
- *(docs#67)* Align prepared study route response DTO with StudyDetail ([`6ab75e8`](https://github.com/wilsonborba/api_for_apps/commit/6ab75e89e28ae5ec4aeb0219a0d651d87984a5d1))
- *(docs)* Portable workspace discovery and certifications 43 contracts ([`d270c0c`](https://github.com/wilsonborba/api_for_apps/commit/d270c0ce3d6bd477b5cdf6404e98958a5679f106))
- *(docs#67)* Discover owner quiz summary and complete attempt history filters ([`506ae54`](https://github.com/wilsonborba/api_for_apps/commit/506ae54fa81b42f234506bce26a6eeffcb5a4a4b))
- *(docs#67)* Resolve dangling local schema references and enforce whole-document integrity ([`078be58`](https://github.com/wilsonborba/api_for_apps/commit/078be582548c2d0d5098fd16ec6f549941c3ea2e))
- *(docs#67)* Map annotations instant items to discovered ItemWrite schema ([`b530076`](https://github.com/wilsonborba/api_for_apps/commit/b53007647d5e207831b850a0a058058fdaeb7c16))
- *(docs#67)* Map annotations prepared certification route to discovered DTOs ([`f06d8d8`](https://github.com/wilsonborba/api_for_apps/commit/f06d8d8e2095c6d2cba37a1001a77d29a5177e84))
- *(docs#67)* Freeze committed openapi artifact with prepared certification route ([`1cb2733`](https://github.com/wilsonborba/api_for_apps/commit/1cb2733a2220be29c292d2be20fed60db6fe11bb))
- *(docs#67)* Document certifications visual jobs, upload, png stream, and deprecate legacy visual ([`eeba288`](https://github.com/wilsonborba/api_for_apps/commit/eeba2881796ebec0d6017275fc6d054a60f55487))
- *(docs#67)* Bind accepted notes snapshot 7e97d15 and hash 9db4bdb7 ([`b02dc6e`](https://github.com/wilsonborba/api_for_apps/commit/b02dc6e1ed8735e611c976b1f3ad9af19c2fcac4))
- *(docs#67)* Document visual admission error responses and remove legacy requestBody ([`8b07c01`](https://github.com/wilsonborba/api_for_apps/commit/8b07c01079df300d367ea1f9acae5c29fd389285))
- *(docs)* Clarify visual upload 400 insertion failure semantics ([`52f035b`](https://github.com/wilsonborba/api_for_apps/commit/52f035bd1db0da8b653974f9e5898c76024f10af))
- *(docs#67)* Match dual JSON and multipart sources request formats ([`19b9119`](https://github.com/wilsonborba/api_for_apps/commit/19b9119fcfd0d29dfce4c586c42bfe765caf1a64))
- *(docs#67)* Regenerate openapi spec with accurate UploadSourceBody semantics ([`b43b429`](https://github.com/wilsonborba/api_for_apps/commit/b43b429b252c695c6891b7072171ecea7e5b0680))
- *(docs#67)* Update author question visual GET 200 header to no-store matching backend presentation middleware ([`0eccf9a`](https://github.com/wilsonborba/api_for_apps/commit/0eccf9a15d371f4ebbcb73093531f5a90e829272))
- *(docs#67)* Describe schema 2 question visual receipt and pinned-attempt contract ([`832b7a0`](https://github.com/wilsonborba/api_for_apps/commit/832b7a02a58ede5667d27ebeb51645a04d3ec3e1))
- *(docs#67)* Bind exact visual upload receipt, attempt visual refs, and generator provenance ([`495c1f7`](https://github.com/wilsonborba/api_for_apps/commit/495c1f7fcaafda561240f7452c5691a5e9e145f8))
- *(docs#67)* Retain accepted V2 routes and parse conditional serde fields ([`c75ed20`](https://github.com/wilsonborba/api_for_apps/commit/c75ed2019107d4c1a912091583ed66860f738c89))
- *(docs)* Add required headers to cURL samples, Notes 428 status, and Cortex child error statuses ([`150e31a`](https://github.com/wilsonborba/api_for_apps/commit/150e31ab2f281789b3607fac93009e2e2f00dd6d))
- *(docs#67)* Add X-CSRF-Token to support cURL samples, map Notes 409/422 without 412, and add Cortex 403/404 statuses ([`56682b2`](https://github.com/wilsonborba/api_for_apps/commit/56682b2a9b802d36a07e81501988046a49d37fc5))
- *(gateway#67)* Derive trusted x-access-level 1 for key-only admin requests to Certifications ([`9437af4`](https://github.com/wilsonborba/api_for_apps/commit/9437af43a3401fa73f9b5ba4b04d6d7b300ee45f))
- *(proxy)* Classify app downloads as public routes ([`0a5801f`](https://github.com/wilsonborba/api_for_apps/commit/0a5801fddaba58be2100c1862a3a53514a6addb9))
- *(docs)* Document Annotations app release downloads ([`c5821ed`](https://github.com/wilsonborba/api_for_apps/commit/c5821ed3aee653f9edc68a12eebfcf6a52995f40))

### Other Changes

- Merge remote-tracking branch 'origin/feature/main' into feature/58-log-streams ([`a8d911f`](https://github.com/wilsonborba/api_for_apps/commit/a8d911f7789e40badc96f7c391e9c158cc158600))
- Add relational frontend telemetry (#59) ([`2ea8832`](https://github.com/wilsonborba/api_for_apps/commit/2ea8832436cae401a1316f6ff21718db6cb93922))
- Update screen_trail telemetry documentation (#63) ([`7aa23f6`](https://github.com/wilsonborba/api_for_apps/commit/7aa23f6794e46dda41140264d5b5f20354ed7800))
- Add the installed-app login handoff (#64) ([`4c2a133`](https://github.com/wilsonborba/api_for_apps/commit/4c2a133d733a8b25d3b2467be09fda3d4c7df953))
- Report network refusal and test the Valkey swap path (#64) ([`a416a8e`](https://github.com/wilsonborba/api_for_apps/commit/a416a8efd78f4fff3fa85e4f43a7b0763c51193e))
- Add installed-app browser continuation (#65) ([`b43a15c`](https://github.com/wilsonborba/api_for_apps/commit/b43a15ce921855158101de8e8464c4b13cebc011))
- Add central Free plan catalog (#66) ([`f347d23`](https://github.com/wilsonborba/api_for_apps/commit/f347d23b72a0fcf5aeb34faa6a6f304e4efc81b0))
- Add central waitlist and FK-backed support tickets (#57) ([`6ba2086`](https://github.com/wilsonborba/api_for_apps/commit/6ba2086a8461c322a7f1cc268a3a31b7a05b206c))
- Add the support ticket user foreign key (#57) ([`6835f46`](https://github.com/wilsonborba/api_for_apps/commit/6835f46616f604fe59296a68815a4aa4b64b3f0e))
- Key the rate limiter by the trusted client IP (#69) ([`1669e7b`](https://github.com/wilsonborba/api_for_apps/commit/1669e7b2e3cff9cba30c3822d97c33a5c20adbc9))
- Drop dead rate headers in tests and tools (#69) ([`b1b0c50`](https://github.com/wilsonborba/api_for_apps/commit/b1b0c502d1afdae5a2f7bd530de4b15325d85191))
- Forward account display names (#71) ([`23e9154`](https://github.com/wilsonborba/api_for_apps/commit/23e915483b90076c2b1bccf6c090178dcd6fdac4))
- Complete login location and cancellation (#64) ([`b81f5d8`](https://github.com/wilsonborba/api_for_apps/commit/b81f5d8d64d6d3ccb373f36fbd7be21e48ff8b86))
- Strip client permission identity headers (#72) ([`7a0442d`](https://github.com/wilsonborba/api_for_apps/commit/7a0442d2afdeb7c1e7d62d900216be446bc2ffdd))
- Enforce ticket constraints on new writes (#68) ([`4a8517b`](https://github.com/wilsonborba/api_for_apps/commit/4a8517b1f67d281ef3c92b0a971ad23b1b84474b))
- Make recording deadline test deterministic (#70) ([`77fad56`](https://github.com/wilsonborba/api_for_apps/commit/77fad563d51c497da64e3c07b71af2e9dab7b6b6))
- Expose v2 Annotations gateway routes and central docs (#73) ([`de9b84b`](https://github.com/wilsonborba/api_for_apps/commit/de9b84b5f99f977e90fe5e234eaa944aae21cb65))
- Merge branch 'feat/74-annotations-exchange-origin' into feature/main ([`2d71d73`](https://github.com/wilsonborba/api_for_apps/commit/2d71d731b493ecfc1f52c180d95b680579b1a971))
- Merge branch 'fix/74-public-origin-privacy' into feature/main (#74) ([`ebb136b`](https://github.com/wilsonborba/api_for_apps/commit/ebb136ba02d8322f77c169ae225d17152f5dbe10))
- Merge branch 'fix/67-central-docs' into feature/main (#67) ([`b50da20`](https://github.com/wilsonborba/api_for_apps/commit/b50da20f64a189ea36f8897710744ce4b39e89e4))
- Integrate verified app download contracts ([`ccf639b`](https://github.com/wilsonborba/api_for_apps/commit/ccf639bccf4ec8d353d7edee03d4c8f3d79e1613))

### Documentation

- Record the app catalog foundation (#57) ([`2c178db`](https://github.com/wilsonborba/api_for_apps/commit/2c178db97eeebe529cb3eb0ba268ac1d2ae69e4b))
- *(logs)* Record the stream and retention safety locks (#58) ([`2aa8e32`](https://github.com/wilsonborba/api_for_apps/commit/2aa8e32681b21402487b00d239ad3c2def59f154))
- Consolidate unreleased observability changes (#58) ([`aaf136a`](https://github.com/wilsonborba/api_for_apps/commit/aaf136a92526f8aa989b90b18ec40ffb8caf6645))
- *(changelog)* Record relational telemetry changes ([`66d84f8`](https://github.com/wilsonborba/api_for_apps/commit/66d84f805a10901c5eada34b03c9a4dbb0b66fc3))
- *(telemetry)* Link screen_trail and transport setup (#63) ([`11ead89`](https://github.com/wilsonborba/api_for_apps/commit/11ead89e547626e616b9c08f92dc0c4d5e449b93))
- *(auth)* Document the installed-app handoff contracts (#64) ([`08b1db8`](https://github.com/wilsonborba/api_for_apps/commit/08b1db826f2742c13100b1d288980213eac1b2d7))
- *(changelog)* Record the installed-app login handoff (#64) ([`e8b0260`](https://github.com/wilsonborba/api_for_apps/commit/e8b02601067f9ff6def8d780d852e8bd15f447c7))
- *(auth)* Document the network refusal answer and Valkey tests (#64) ([`088b930`](https://github.com/wilsonborba/api_for_apps/commit/088b93020478e9cbfdb34b652ea1f39a21616d81))
- *(changelog)* Record the handoff review fixes (#64) ([`1595ba8`](https://github.com/wilsonborba/api_for_apps/commit/1595ba81d9215258a853ce05d93a592cfba113f9))
- *(changelog)* Record the trusted rate limit client IP (#69) ([`a5a7e56`](https://github.com/wilsonborba/api_for_apps/commit/a5a7e56e4fe1bdbbc231aee154e45a16cf275884))
- *(#67)* Refresh gateway OpenAPI specs and pending-review route docs ([`1ec698e`](https://github.com/wilsonborba/api_for_apps/commit/1ec698ef1b4c8afefee77e603de4e88da4fda25d))
- *(#67)* Refresh gateway OpenAPI specs from accepted and held source trees ([`7eea3e9`](https://github.com/wilsonborba/api_for_apps/commit/7eea3e93174585a9a137458162d951fdb0f483bf))
- *(gateway)* Pin accepted certifications source and eliminate private fallback paths ([`4a3281b`](https://github.com/wilsonborba/api_for_apps/commit/4a3281b9146eaca579eb2a4489043a0ab46937fa))
- *(gateway)* Resolve Cortex and consumer response contracts ([`8d4e379`](https://github.com/wilsonborba/api_for_apps/commit/8d4e37905c852d1f514871caa9162fc8d786f23c))
- *(gateway#67)* Refresh reviewed OpenAPI artifact ([`5f5c6df`](https://github.com/wilsonborba/api_for_apps/commit/5f5c6df36355269bb73a8d5cf55903d1977da879))
- Integrate reviewed API artifact and source fixes ([`5d39a15`](https://github.com/wilsonborba/api_for_apps/commit/5d39a1520edec5edf1fa6436d0c89778a4dc9e0f))
- *(gateway)* Add Cortex tool contracts ([`aa03ff9`](https://github.com/wilsonborba/api_for_apps/commit/aa03ff92ad16133dacf64e31e4ee77eaf077bfaa))
- *(gateway)* Use exact heartbeat receipt ([`5f7cbd8`](https://github.com/wilsonborba/api_for_apps/commit/5f7cbd8112fc4b8dac4dc27b37272e0a4e996839))
- *(gateway)* Integrate Cortex agent contracts for 1.4.0 ([`fa9d31e`](https://github.com/wilsonborba/api_for_apps/commit/fa9d31ef3b37a0386d4cb89cc1a040c49d2b2ea3))

### Testing

- *(logs)* Hide expired rows before the next purge tick (#58) ([`60fb5e9`](https://github.com/wilsonborba/api_for_apps/commit/60fb5e97cd85208cf222593e14ed4b61b5bf99af))
- *(auth)* Drop the dead X-Forwarded-For rate key and use the tunnel header in tools (#69) ([`9c8db54`](https://github.com/wilsonborba/api_for_apps/commit/9c8db54d38d44ac4c8fb52b3883c7acdad59dad4))
- *(logs)* Pause time after recording startup (#70) ([`7771f24`](https://github.com/wilsonborba/api_for_apps/commit/7771f241234b89e2a78aa8ac354f79d6088c6db9))
- *(proxy)* Format and clean method assertions ([`b3171fa`](https://github.com/wilsonborba/api_for_apps/commit/b3171fa9258723cf016077dd88dcbf664c6858da))

### Miscellaneous Tasks

- *(release)* Synchronize v1.3.0 back to development ([`891c6f4`](https://github.com/wilsonborba/api_for_apps/commit/891c6f452c2fb8205b45751fc0527971bce4208b))
- *(release)* Synchronize v1.3.0 back to feature main ([`18b5cda`](https://github.com/wilsonborba/api_for_apps/commit/18b5cda5af3ba12b2e2e22ded4ea3466be084e95))
- Synchronize app catalog with the completed release ([`ec5e05f`](https://github.com/wilsonborba/api_for_apps/commit/ec5e05f5d41f947b18378736e0cdbe179dde6b30))
- *(v2)* Merge #61 read Cortex v2 logs through SSE ([`4fb68f2`](https://github.com/wilsonborba/api_for_apps/commit/4fb68f235f4dc6b0ed6713cfa426b4ae671e6c9d))
- *(v2)* Merge #62 discover-cortex-rust-contracts ([`6c95d98`](https://github.com/wilsonborba/api_for_apps/commit/6c95d98ec92b57a6741ceed4865a42446e2f44ea))
- *(v2)* Merge #62 refresh-final-contract-source-hashes ([`0d78620`](https://github.com/wilsonborba/api_for_apps/commit/0d78620dca790bbcdeeba3f7adc14d7a571a6844))
- *(release)* Integrate gateway 1.4.0 ([`be0032b`](https://github.com/wilsonborba/api_for_apps/commit/be0032baf537e30de7ceddc2e1c7b6950000b07c))
- *(release)* Synchronize v1.3.0 back to release/main ([`231ee24`](https://github.com/wilsonborba/api_for_apps/commit/231ee2480b684f2d5d26b78abd8a921ba08abaf6))
- *(release)* Preserve gateway release branch history ([`d47b9a4`](https://github.com/wilsonborba/api_for_apps/commit/d47b9a496e46b4f7121716fe436d7aef4889d3d7))
- *(release)* Release gateway v1.4.0 ([`4e339af`](https://github.com/wilsonborba/api_for_apps/commit/4e339afab8b330e512ef9788a7aebdba1d192c82))
## [1.3.0] - 2026-10-26

### Features

- Register Annotations upstream and browser origin (#53) ([`c8b3c01`](https://github.com/wilsonborba/api_for_apps/commit/c8b3c01b29a2c4c4f2357705f53894fafb0a191e))
- Merge Annotations registration (#53) ([`5b38072`](https://github.com/wilsonborba/api_for_apps/commit/5b380724c28b3dd7d71c3cca7fe3d789d8d2f4f9))
- Enforce Annotations admin policy and stream temporary uploads (#54) ([`ac17f7b`](https://github.com/wilsonborba/api_for_apps/commit/ac17f7bc92992906b92bb6a9ff0d316f7fea5e73))
- Merge Annotations proxy boundary (#54) ([`7ac10d0`](https://github.com/wilsonborba/api_for_apps/commit/7ac10d08fb41e79577580a65bb6a8981af972cf0))
- Merge Annotations gateway integration (#55) ([`7dd495f`](https://github.com/wilsonborba/api_for_apps/commit/7dd495f5e6a65d02d6c061b199b6736b6f7d2511))
- Allow public removal of Annotations Instant Share items (#56) ([`5083ef9`](https://github.com/wilsonborba/api_for_apps/commit/5083ef9216d25b1215f76b70b86cf283075ae264))
- Merge public Instant Share item removal route (#56) ([`a143bd4`](https://github.com/wilsonborba/api_for_apps/commit/a143bd44007bf791b8df65fe6fe7b27c58f21058))

### Bug Fixes

- *(auth)* Restrict the full user list to administrators (#24) ([`2e905a6`](https://github.com/wilsonborba/api_for_apps/commit/2e905a69bacac309ce58a50b3b2862e965f749d8))
- *(auth)* Merge administrator-only user list (#24) ([`405e5ee`](https://github.com/wilsonborba/api_for_apps/commit/405e5ee1ea2f807ec47b74c180aeb16f1722397e))
- *(proxy)* Never forward client credentials to backends (#25) ([`e73581c`](https://github.com/wilsonborba/api_for_apps/commit/e73581cb5b2f20b1c19973534eb61ba08991d375))
- *(proxy)* Merge credential stripping at the gateway boundary (#25) ([`880c661`](https://github.com/wilsonborba/api_for_apps/commit/880c66165cf4f634b73f3581f5329c39f2034225))
- *(auth)* Compare admin key and CSRF tokens in constant time (#26) ([`5126329`](https://github.com/wilsonborba/api_for_apps/commit/5126329f55f21fff761e7a57078f1aa924376841))
- *(auth)* Merge constant-time secret comparison (#26) ([`6c5e56d`](https://github.com/wilsonborba/api_for_apps/commit/6c5e56d0206c8c3672e9f90bfcbf177b246d0a31))

### Testing

- Verify Annotations contracts and gateway deployment (#55) ([`0f7a1d5`](https://github.com/wilsonborba/api_for_apps/commit/0f7a1d5d067020053a8d90af721640873e8e7f6c))
- *(proxy)* Prove the Reports public parent never opens protected children ([`4e26664`](https://github.com/wilsonborba/api_for_apps/commit/4e266641c3a490f56d346efa3d34559b731bed75))
- *(proxy)* Merge Reports route policy coverage ([`4fe1301`](https://github.com/wilsonborba/api_for_apps/commit/4fe1301c665d2da79692a360ab6a42e301b21f4c))

### Miscellaneous Tasks

- *(release)* Synchronize v1.2.1 back to release ([`dfa7e86`](https://github.com/wilsonborba/api_for_apps/commit/dfa7e867bee7fe0976fa0f951fefdbd420440136))
- *(release)* Synchronize v1.2.1 back to development ([`d0f1122`](https://github.com/wilsonborba/api_for_apps/commit/d0f1122a15681be035e70aba6bfb97a1b57dbead))
- *(release)* Synchronize v1.2.1 back to feature main ([`3677b8f`](https://github.com/wilsonborba/api_for_apps/commit/3677b8fe335ace3878b89742b139f40d98c916cf))
- *(release)* Document v1.3.0 Annotations integration ([`5e36504`](https://github.com/wilsonborba/api_for_apps/commit/5e365043e383e6bdfe98cd2c85c496ca09e04b89))
- *(docs)* Format secret comparison and refresh central source hashes ([`502dfbe`](https://github.com/wilsonborba/api_for_apps/commit/502dfbe9e046035dc1cb96bcac226338128b83dd))
- *(release)* Merge v1.3.0 changelog ([`e880266`](https://github.com/wilsonborba/api_for_apps/commit/e880266502e526c87eaea42a6c259e439930e563))
- *(release)* Promote v1.3.0 to development ([`49d63b7`](https://github.com/wilsonborba/api_for_apps/commit/49d63b757582115c91064f634c4fc3f9ded03368))
- *(release)* Publish v1.3.0 ([`48f8e53`](https://github.com/wilsonborba/api_for_apps/commit/48f8e5310881ae41de8dceb604577845d2e8073b))
## [1.2.1] - 2026-10-25

### Bug Fixes

- *(api)* Repair OAuth and verse lookup, render Docs once with local assets ([`2afeb42`](https://github.com/wilsonborba/api_for_apps/commit/2afeb428289085cbcb979d45dd6cbfd2e06d9138))
- *(api)* Integrate Rust v1.2.1 corrections and cleanup ([`47c4f8f`](https://github.com/wilsonborba/api_for_apps/commit/47c4f8f52d38d98ce6bd54889e36c7775ec1bb89))

### Miscellaneous Tasks

- *(release)* Synchronize v1.2.0 back to release ([`a978b1f`](https://github.com/wilsonborba/api_for_apps/commit/a978b1f2d502efea0150bba481fd101965b5ccff))
- *(release)* Synchronize v1.2.0 back to development ([`f6bdb57`](https://github.com/wilsonborba/api_for_apps/commit/f6bdb57d05c2b0d007c866a7f192ebbe71092230))
- *(release)* Synchronize v1.2.0 back to feature main ([`258684e`](https://github.com/wilsonborba/api_for_apps/commit/258684e54b72b06cb67df384fa2c03adbc858fea))
- *(release)* Promote Rust v1.2.1 fixes to development ([`223d375`](https://github.com/wilsonborba/api_for_apps/commit/223d375a65d01aac3f7154dd51733df23a944ba6))
- *(release)* Publish Rust v1.2.1 ([`8c2772c`](https://github.com/wilsonborba/api_for_apps/commit/8c2772c45e385ea0c262af6524e136c1819ae156))
## [1.2.0] - 2026-10-25

### Features

- *(rust)* Port gateway authentication storage and application APIs ([`1d162b3`](https://github.com/wilsonborba/api_for_apps/commit/1d162b385fd6cabe188660db2895fecb239953a6))
- *(docs)* Refresh central source inventory and verify admin live streams ([`a0bc412`](https://github.com/wilsonborba/api_for_apps/commit/a0bc41205bfd9686a6aa81180e69225e04706ca9))
- *(docs)* Detect source changes and reload central contracts without downstream specs ([`820fae8`](https://github.com/wilsonborba/api_for_apps/commit/820fae86498185fde45e90ad86d42e0c125d4681))

### Bug Fixes

- *(contracts)* Infer typed request models and preserve validation errors ([`2976aa3`](https://github.com/wilsonborba/api_for_apps/commit/2976aa3031d040a702d331373513ae5f68da1d6a))
- *(auth)* Preserve support authorization before request validation ([`7ef4216`](https://github.com/wilsonborba/api_for_apps/commit/7ef4216d79de6bb31bde3d5dcd9fcd34795f74c3))
- *(verification)* Validate workload responses and initialize branded Scalar explicitly ([`cc10093`](https://github.com/wilsonborba/api_for_apps/commit/cc10093d3c3f0cad5973df82c4633ada5326dfcb))
- *(runtime)* Preserve required configuration and provider identity validation ([`3405086`](https://github.com/wilsonborba/api_for_apps/commit/3405086eb31bf30e492c7038513b4e394fbf856e))
- *(auth)* Reject empty provider identities and malformed required configuration ([`399e38b`](https://github.com/wilsonborba/api_for_apps/commit/399e38b7c4aa0b76b7add3bcdf20c8878124b127))

### Refactor

- *(rust)* Retire Python runtime and preserve migration and API contracts ([`7aabdf6`](https://github.com/wilsonborba/api_for_apps/commit/7aabdf66e61ba32ece92d07608648ff3613ceda2))
- *(architecture)* Separate Rust adapters and services and verify validation parity ([`0e91da8`](https://github.com/wilsonborba/api_for_apps/commit/0e91da8efc74ffe6d092eb3014c4d6e2013d85f6))
- *(rust)* Integrate verified gateway migration ([`b3332ae`](https://github.com/wilsonborba/api_for_apps/commit/b3332ae1334af9e5b2f9b33b1668b4b3b829701b))

### Documentation

- *(api)* Verify request examples and session requirements for central contracts ([`f751354`](https://github.com/wilsonborba/api_for_apps/commit/f751354642b91a904b370b8f4b172b68a8a6c484))
- *(api)* Explain API contracts and generate deterministic central documentation ([`1a5959d`](https://github.com/wilsonborba/api_for_apps/commit/1a5959da329e470e239de2c7f0611934a802a5ab))

### Testing

- *(migration)* Map Python behavior and record reproducible isolated baseline ([`23583d2`](https://github.com/wilsonborba/api_for_apps/commit/23583d239d670706618a2aaa4905deb058dc9cf4))
- *(migration)* Integrate Python map and baseline tooling ([`eed3762`](https://github.com/wilsonborba/api_for_apps/commit/eed37621326f19a82826b82e6b5cc50c0fcce348))
- *(migration)* Use verified baseline tools for Rust implementation ([`42b4fa7`](https://github.com/wilsonborba/api_for_apps/commit/42b4fa7040bdba1986d0472105fcc17f7a89d5c9))

### Miscellaneous Tasks

- *(release)* Synchronize v1.1.0 back to release ([`e4a71d7`](https://github.com/wilsonborba/api_for_apps/commit/e4a71d79ecfb68bc39cf0d128493bad92dd38fe8))
- *(release)* Synchronize v1.1.0 back to development ([`fc95afb`](https://github.com/wilsonborba/api_for_apps/commit/fc95afb2f5d19658b93c0e6145bdd2340d24d164))
- *(release)* Synchronize v1.1.0 back to feature/main ([`ac0a2eb`](https://github.com/wilsonborba/api_for_apps/commit/ac0a2ebb7acaf5c95358ea85de3403967b8cd72a))
- *(release)* Promote verified Rust gateway to development ([`e850715`](https://github.com/wilsonborba/api_for_apps/commit/e850715485e2b542e5ff530e9704b01ede87e264))
- *(release)* Publish Rust v1.2.0 ([`44fdbca`](https://github.com/wilsonborba/api_for_apps/commit/44fdbcaa1ae0d12e54e56be41c57d42664ff6765))
## [1.1.0] - 2026-10-25

### Features

- *(security)* Enforce admin authorization for diagnostic, metrics, and log streaming routes ([`2008d9c`](https://github.com/wilsonborba/api_for_apps/commit/2008d9c64812c321435c14feaf0c77d016f9bfe0))
- *(security)* Enforce server-only telemetry identity and browser origin validation ([`2927182`](https://github.com/wilsonborba/api_for_apps/commit/2927182502233c6a743e54474a55dd0a1697c980))
- *(settings)* Add cortex to available apps and register local exchange origins ([`3e50fa6`](https://github.com/wilsonborba/api_for_apps/commit/3e50fa6b80e4eec93519e02d3511beb889700627))
- *(proxy)* Integrate domain_api backend and domain frontend into central gateway ([`7430d59`](https://github.com/wilsonborba/api_for_apps/commit/7430d59cf3aa9929bca7ba7adadc40894e45b805))
- *(legal)* Implement terms-of-service/privacy-policy acceptance API ([`0fdf071`](https://github.com/wilsonborba/api_for_apps/commit/0fdf071f21959de716b62b1f6a233dcce25edcc7))
- *(telemetry)* Add /v1/client-reports route alias for client error ingestion ([`c25bb28`](https://github.com/wilsonborba/api_for_apps/commit/c25bb28d5eb1cd121c4465e7e8104cf955d3ada3))
- *(domain)* Proxy /system/health and admin /system/sync-stats routes ([`ed2b06a`](https://github.com/wilsonborba/api_for_apps/commit/ed2b06ab25e6a030645245c88660d5fcf7b04ee9))
- *(proxy)* Register wilson_borba_api with public GET and admin-gated mutations ([`f2d26c4`](https://github.com/wilsonborba/api_for_apps/commit/f2d26c4b4de3a5b0713a955712e1825e1596c188))
- Proxy reports through headless engine ([`804731b`](https://github.com/wilsonborba/api_for_apps/commit/804731b3f2cfa196a8063ee4cf4abc13bc7dad03))
- *(settings)* Allow the Reports app in the session exchange ([`87c3ff6`](https://github.com/wilsonborba/api_for_apps/commit/87c3ff6993348dae622e110652009ea8d0a5fdde))

### Bug Fixes

- Per-request cookie domain, remove dead cortex anonymous-auth router ([`71c8b83`](https://github.com/wilsonborba/api_for_apps/commit/71c8b83406ab0acb558cfa184100f5bc161c0533))
- Add cortex.asodya.com to the CORS allowlist ([`fdc135a`](https://github.com/wilsonborba/api_for_apps/commit/fdc135af5de80ed180dc98c1eba3863e1bfcda33))
- *(auth)* Add asodya-domain to allowed applications setting allowlist ([`ddd5ffb`](https://github.com/wilsonborba/api_for_apps/commit/ddd5ffb804246fba33cd2fb5c97e508efa94a68b))
- *(auth)* Remove legacy domain key and rely exclusively on asodya-domain ([`9d7ac76`](https://github.com/wilsonborba/api_for_apps/commit/9d7ac762e9eeb03b6b8691c9825e0f67bab4a5d9))
- *(auth)* Support both domain and asodya-domain in allowed applications setting and allowed origins setting ([`6cf0451`](https://github.com/wilsonborba/api_for_apps/commit/6cf04510f8f6e3b410ea657ee1c2843fd8713a3e))
- *(legal)* Add /legal/status and /legal/accept to FORCE_AUTH_PROXY_ROUTES to pass x-uuid header ([`077ca5e`](https://github.com/wilsonborba/api_for_apps/commit/077ca5e0f2d189ee9bdaff0b2681d11d8b61fe06))
- Allow public reports landing reads ([`83da2db`](https://github.com/wilsonborba/api_for_apps/commit/83da2dbc7799ed81047a45499067e2b4a0fa2f25))
- Allow Reports browser CORS preflight ([`acbfe0e`](https://github.com/wilsonborba/api_for_apps/commit/acbfe0ea24b7453c4a685616c327b23d6c027583))

### Other Changes

- Feature/admin-logs-guard into feature/main ([`db66b5e`](https://github.com/wilsonborba/api_for_apps/commit/db66b5ee7cd4c65b1b3ffc44b2ed1c542f169bb0))
- Feature/main into development ([`b1cd51a`](https://github.com/wilsonborba/api_for_apps/commit/b1cd51a80fe6f890114cf5f01388963eb416b054))
- Merge branch 'feature/main' into development ([`7552d88`](https://github.com/wilsonborba/api_for_apps/commit/7552d882140db8d0b8c0050ca63e899f6e03f744))
- Merge branch 'feature/main' into development ([`1e536e2`](https://github.com/wilsonborba/api_for_apps/commit/1e536e21e7d2c32bf9a59467a97b32d2e956630a))
- Feature/28-domain-gateway-integration into feature/main ([`fb5ec93`](https://github.com/wilsonborba/api_for_apps/commit/fb5ec93176c769815c3d868c4ff6201ab52949a7))
- Implement terms-of-service/privacy-policy acceptance API (#29) ([`c5da849`](https://github.com/wilsonborba/api_for_apps/commit/c5da8498b088627b43073d629311fff90cae4c3c))
- Revert legal-acceptance API, moved to domain_api instead ([`cb395a8`](https://github.com/wilsonborba/api_for_apps/commit/cb395a8cb33c0bed7534a9aeee31e5d9e3605a88))
- Fix/exchange-allowed-apps-allowlist into feature/main ([`bf2f267`](https://github.com/wilsonborba/api_for_apps/commit/bf2f267dfb8d6ddaaa8b179309535f47da2fdf64))
- Fix/remove-domain-legacy-allowlist into feature/main ([`9598618`](https://github.com/wilsonborba/api_for_apps/commit/95986189d7b633d71291279d2d75588491a564ec))
- Fix/support-both-domain-and-asodya-domain-exchange-apps into feature/main ([`f371048`](https://github.com/wilsonborba/api_for_apps/commit/f3710483e74ce27c3b2eda327aa08983d56282a3))
- Merge branch 'feature/remove-legacy-domain-identifier' into feature/main ([`e2b3b65`](https://github.com/wilsonborba/api_for_apps/commit/e2b3b65db08677068e197b3d96636e7f31327843))
- Merge branch 'feature/main' into development ([`f467a7c`](https://github.com/wilsonborba/api_for_apps/commit/f467a7cc71bad0e0aca2afefbac4c779f0e3fae0))
- *(gateway)* Force authentication on /projects/*/files* ([`ad85289`](https://github.com/wilsonborba/api_for_apps/commit/ad8528981232d7fa57ba0d989b334e1d58f14672))
- Merge branch 'feature/main' into development ([`bab8e97`](https://github.com/wilsonborba/api_for_apps/commit/bab8e972a72cec4ea9ed74bc37e0ee3df94eabbd))
- Merge branch 'feature/main' into development ([`f55b607`](https://github.com/wilsonborba/api_for_apps/commit/f55b607f8f257dd2ce7525e12d09571940807fec))
- Merge branch 'feature/wilson-borba-gateway-integration' into feature/main ([`e06526c`](https://github.com/wilsonborba/api_for_apps/commit/e06526c49361c15479b406ad48b64cd253c9a041))
- Merge branch 'feature/reports-exchange' into feature/reports-gateway ([`6e116f1`](https://github.com/wilsonborba/api_for_apps/commit/6e116f1b996e252e03bb40d834fc80c70693cec4))
- Merge branch 'feature/reports-gateway' into feature/main ([`eee9df2`](https://github.com/wilsonborba/api_for_apps/commit/eee9df2064aa492e2a3905af2ccc915874c5ddc6))

### Refactor

- *(security)* Restrict log protection rule strictly to /logs* paths ([`e812bd2`](https://github.com/wilsonborba/api_for_apps/commit/e812bd2399f3439ef8e37c2050a541db6833f55c))
- *(telemetry)* Consolidate client-error route to /apps/api/v1/client-error and drop legacy db table ([`8eaba55`](https://github.com/wilsonborba/api_for_apps/commit/8eaba55efe583c99a1fc8418955e1c4b334dc247))
- Standardize routes under /apps and remove legacy cortex/telemetry aliases ([`165b785`](https://github.com/wilsonborba/api_for_apps/commit/165b785d8edb5ad8d54189a50c2a8d4a7bfc6fe2))
- *(auth)* Remove legacy 'domain' app identifier in favor of 'asodya-domain' ([`7977207`](https://github.com/wilsonborba/api_for_apps/commit/7977207a4e4e19933bee3c8301fc742ae1d1259f))

### Documentation

- Exclude telemetry, waitlist, and support endpoints from OpenAPI documentation ([`4c5b483`](https://github.com/wilsonborba/api_for_apps/commit/4c5b4838db0263ade3161d86df28da3196321bf1))

### Miscellaneous Tasks

- *(release)* Merge release/v1.0.0 into main ([`8b10b39`](https://github.com/wilsonborba/api_for_apps/commit/8b10b394873f25ba64978758e6246bf4ee438422))
- *(release)* Sync release/v1.0.0 back to release/main ([`cdcf7f8`](https://github.com/wilsonborba/api_for_apps/commit/cdcf7f8151858f6d5604f9f59917ec6ef96e3a30))
- *(release)* Sync release/v1.0.0 back to development ([`79fa870`](https://github.com/wilsonborba/api_for_apps/commit/79fa8702e00ada865d9cdfcf4d98f1a2007adb2f))
- *(release)* Sync release/v1.0.0 back to feature/main ([`1d24efd`](https://github.com/wilsonborba/api_for_apps/commit/1d24efdbb984ad92d67fcf48b4f898abf4dfed9e))
- *(release)* Sync release/v1.1.0 back to feature/main ([`728efa8`](https://github.com/wilsonborba/api_for_apps/commit/728efa8c69421ef822e337e6eb7ba012556250d9))
- Regenerate CHANGELOG from conventional commits history ([`1593549`](https://github.com/wilsonborba/api_for_apps/commit/1593549ede7bd9994ef9c1ca4d7942895b9e74e0))
- *(release)* Integrate Python v1.1.0 baseline ([`8752fc1`](https://github.com/wilsonborba/api_for_apps/commit/8752fc1d2f538e576e6092131903dcff475bb046))
- *(release)* Integrate Python v1.1.0 into development ([`5943713`](https://github.com/wilsonborba/api_for_apps/commit/594371387768dacfa4d46e71e881ff44702a7971))
- *(release)* Publish Python v1.1.0 ([`d32507c`](https://github.com/wilsonborba/api_for_apps/commit/d32507cdbb0e3433ee7707f38b9875a01cd6cc09))

### Revert

- Move legal-acceptance API to domain_api instead of api_for_apps ([`e711839`](https://github.com/wilsonborba/api_for_apps/commit/e711839032f443eed6af627951e0397b30fcf4fe))
## [1.0.0] - 2026-09-08

### Features

- *(auth)* Implement basic API key auth with protected and open endpoints ([`b57d19b`](https://github.com/wilsonborba/api_for_apps/commit/b57d19b78fc6a2e3a6a163d61b1ba21644f88c32))
- *(routes)* Organized the initial structures for both entities app and user ([`7f4b27a`](https://github.com/wilsonborba/api_for_apps/commit/7f4b27a3253248a3326a09a82770905a4ba9538f))
- *(db)* Created initial structure for user db connections ([`bf7abec`](https://github.com/wilsonborba/api_for_apps/commit/bf7abecec159020cb8873efbab027eeac8964001))
- *(db)* First query into db from api implemented ([`1e33bff`](https://github.com/wilsonborba/api_for_apps/commit/1e33bffdb17e35160e19cbbbe1877217211c410f))
- *(db)* Improved query of all user with firebase + db integration ([`2f3deec`](https://github.com/wilsonborba/api_for_apps/commit/2f3deec79597420c6e32312007889ebb1aa52ba1))
- *(sync)* Created services/handlers/routes for login and sign ([`2aa9f6a`](https://github.com/wilsonborba/api_for_apps/commit/2aa9f6acd290d2a2bc3025af9bf505c3d03b0f69))
- *(db)* Improved query return for login adding firebase user info ([`198c3cf`](https://github.com/wilsonborba/api_for_apps/commit/198c3cf3cd7423c794046071b986d0c205895a07))
- *(auth)* Added a limit rate and hashpassword ([`9c51908`](https://github.com/wilsonborba/api_for_apps/commit/9c519088926894677dfa5d3907156ed7e00aaabd))
- *(sync)* Created initial endpoint for auth apps ([`948d32f`](https://github.com/wilsonborba/api_for_apps/commit/948d32f05c2beefea3e7693b4cf1b07c33e4b467))
- *(auth)* Added a local proxy apps services redirect ([`d9bda0b`](https://github.com/wilsonborba/api_for_apps/commit/d9bda0bd19d79b1bacf11495e49f122bee63b780))
- *(sync)* Initial communication with righ sync/auth process ([`f088883`](https://github.com/wilsonborba/api_for_apps/commit/f088883830ae67b70294ce591c54577f797700f1))
- *(sync)* Implemented a user id redirect for localhost api ([`0c7d7af`](https://github.com/wilsonborba/api_for_apps/commit/0c7d7afd05d8cc1573c50e6ad63e6f90e91e9930))
- *(app)* Fixed proxy timeout ([`8b619fd`](https://github.com/wilsonborba/api_for_apps/commit/8b619fd35a53af2cb3e479fe583cba18dca85d7c))
- *(user)* Patch some info about the user ([`2ad3bf5`](https://github.com/wilsonborba/api_for_apps/commit/2ad3bf5335a33f79d7a83042fb652a74727a1fbe))
- *(user)* Created new routes info about user ([`3e95fcc`](https://github.com/wilsonborba/api_for_apps/commit/3e95fcccff3bb8981d5355613805cf639095b4c9))
- *(proxy)* Improved to return the same code status proxied ([`8020eb8`](https://github.com/wilsonborba/api_for_apps/commit/8020eb8965bb93ea257fab368f37d413173aa57b))
- *(auth)* Changed a hardcode string that was wrong ([`536d51d`](https://github.com/wilsonborba/api_for_apps/commit/536d51ded1c9e2e50d3706ec381d21a0bcf0018f))
- *(routes)* Added public route allow list for api proxy ([`e279563`](https://github.com/wilsonborba/api_for_apps/commit/e279563476418e455f131f80bc38b2f962a385a4))
- *(auth)* Add Supabase session exchange endpoint ([`f04be4f`](https://github.com/wilsonborba/api_for_apps/commit/f04be4f4a843138353da7a25cfcb2d1b6d0672af))
- *(auth)* Streamline auth flow and add error reporting\n\nRefs #5\nRefs #6\nRefs #7\nRefs #8 ([`e1464b7`](https://github.com/wilsonborba/api_for_apps/commit/e1464b7047451ec54feb9b82388ed63aeca7d6c6))
- *(auth)* Merge backend-driven auth and report intake\n\nCloses #5\nCloses #6\nCloses #7\nCloses #8 ([`7d52e78`](https://github.com/wilsonborba/api_for_apps/commit/7d52e78f010d3b1ce885a7110c813bc63f450784))
- *(dal)* Add Alembic migrations ([`2130baa`](https://github.com/wilsonborba/api_for_apps/commit/2130baaa786f5fd74766a31286eb62c231202a53))
- *(waitlist)* Add extensible public route gateway ([`d97074e`](https://github.com/wilsonborba/api_for_apps/commit/d97074ef4a8c114b1a1cd879f3887d8f9620c0e1))
- *(support)* Add cross-app support ticket system ([`57a1763`](https://github.com/wilsonborba/api_for_apps/commit/57a1763661de91b3052f2695e481ccd0a140a773))
- *(support)* Wire real FSM upload for ticket attachments ([`cd3f2fa`](https://github.com/wilsonborba/api_for_apps/commit/cd3f2facfd6482e9a6adfe51e33cc4c21c488984))
- *(support)* Implement admin authorization via existing access_level ([`8524f79`](https://github.com/wilsonborba/api_for_apps/commit/8524f7957adbfedef7affc29cd0c269fb4b7c506))
- *(proxy)* Add cortex_api proxy with client app attestation ([`a116c22`](https://github.com/wilsonborba/api_for_apps/commit/a116c224e205f9a8b531f5ca66cfbe031334158e))
- *(docs)* Replace Swagger with branded Scalar API reference at /docs ([`0369f2d`](https://github.com/wilsonborba/api_for_apps/commit/0369f2de61caf151849aec3aa9a30ef4b43ebd57))
- *(telemetry)* Client error ingestion pipeline with CouchDB persistence and Redis rate limiting (#22) ([`1298966`](https://github.com/wilsonborba/api_for_apps/commit/12989664ecd3ce8470defd1102709cf2632de238))

### Bug Fixes

- *(db)* Adjusted load token from json ([`0cb04c7`](https://github.com/wilsonborba/api_for_apps/commit/0cb04c7048df9bf356b0b7a056b3ee10a1926cd3))
- *(auth)* No api key on headers ([`708b1e0`](https://github.com/wilsonborba/api_for_apps/commit/708b1e0d27d72b6a019931ee2f867d2c8af5866b))
- *(auth)* Try block to avoid 500 code ([`41c10fd`](https://github.com/wilsonborba/api_for_apps/commit/41c10fdbc8ab8cf5e097263fcbc33ef388d57605))
- *(proxy)* Fixed query params  for quiz api ([`0fbf191`](https://github.com/wilsonborba/api_for_apps/commit/0fbf191fa15bf6017f65ba2c0e0068c6febb6b07))
- *(routes)* Returning sucessful parsed data into string ([`5678802`](https://github.com/wilsonborba/api_for_apps/commit/567880271e835fb87f8c96b7bdfa5ae59ca0499b))
- *(route)* Fixed parsing token ([`ddf0286`](https://github.com/wilsonborba/api_for_apps/commit/ddf028651d1d9f7df1d9074841d8f0e594336ec9))
- *(handlers)* Added some changes that i forgot ([`f81fbfe`](https://github.com/wilsonborba/api_for_apps/commit/f81fbfe325ae855b6b83c4d25efa1391c068c482))
- *(auth)* Forgot to add the accesslevel 3 ([`64f2612`](https://github.com/wilsonborba/api_for_apps/commit/64f2612665f70c974717c91cb2bf1874f3fea5ef))
- *(runtime)* Use Cloudflare production origins ([`72dd426`](https://github.com/wilsonborba/api_for_apps/commit/72dd42674892d331cd69ffa08288421f0e0ec1f7))
- *(runtime)* Merge Cloudflare production origin correction ([`5f49200`](https://github.com/wilsonborba/api_for_apps/commit/5f492000a2570a2f543ea986dd67e57d13e4bef1))
- *(dal)* Adopt existing error-report table ([`250a76f`](https://github.com/wilsonborba/api_for_apps/commit/250a76f55c6582d97d906d3d44bac3dbc27023c7))
- *(auth)* Use Supabase server secret key ([`ae5991c`](https://github.com/wilsonborba/api_for_apps/commit/ae5991c741e2ae0954730722de762a816a68caa2))
- *(auth)* Preserve initiating app through OAuth ([`008fcb8`](https://github.com/wilsonborba/api_for_apps/commit/008fcb8da66471952081a21ac08cc078e5ef2dbc))
- *(auth)* Restrict exchange to approved app origins ([`444ffe1`](https://github.com/wilsonborba/api_for_apps/commit/444ffe1bb4ddc0f43f3ddf7fb6d9d58482af96d3))
- Read Supabase password tokens from response root ([`f78d9e8`](https://github.com/wilsonborba/api_for_apps/commit/f78d9e8b9c063f7a3a005de5b7f9509a680df802))
- Restore Redis session lookup in app proxy ([`b849829`](https://github.com/wilsonborba/api_for_apps/commit/b84982930c2b9a3b9e0e8d5593dc1bd6d82e9f35))
- Expose Supabase password reset rejection ([`c11deaa`](https://github.com/wilsonborba/api_for_apps/commit/c11deaa3fd1c992b8568841878b90b469900fb41))
- Keep password reset provider detail in server logs ([`39aead0`](https://github.com/wilsonborba/api_for_apps/commit/39aead0463f5bf9a996d4d57e5b991db7d16a96b))
- *(cors)* Expand CORS allow_origin_regex for local network IPs and handle preflight headers ([`2eecd71`](https://github.com/wilsonborba/api_for_apps/commit/2eecd7119ea262c035d227196bc7b4a140078f9b))
- *(support)* Mount support router under /apps/{app}/v1/support ([`fe1f654`](https://github.com/wilsonborba/api_for_apps/commit/fe1f654822cedbde66059039ee3ae4f710e7522a))
- *(exchange)* Register cortex in SSO exchange allowlist ([`8771011`](https://github.com/wilsonborba/api_for_apps/commit/87710111a040043d1a6014d21083f728b5607df6))

### Other Changes

- Initial commit ([`a0c29e9`](https://github.com/wilsonborba/api_for_apps/commit/a0c29e9f9812dd21e7ca53a1df83cd4cdd45321e))
- Allow fallback to user auth when admin key invalid ([`c0a8268`](https://github.com/wilsonborba/api_for_apps/commit/c0a82680ac8f6bc99f090803bc501d92e79ff332))
- Add public proxy allowlist for unauthenticated routes ([`3992c05`](https://github.com/wilsonborba/api_for_apps/commit/3992c052b0bb6c8e9097bd4b3155e80fd3d2b001))
- Merge pull request #1 from wilsonborba/codex/implement-public-proxy-for-local-api

Allow public proxy allowlist for unauthenticated routes ([`f99be8c`](https://github.com/wilsonborba/api_for_apps/commit/f99be8cc4d31953c5263a41ef3379abc71a8243d))
- Merge branch 'feature/main' into codex/implement-public-proxy-for-local-api-vq4pn4 ([`37ea713`](https://github.com/wilsonborba/api_for_apps/commit/37ea713f471dbfb66c75e8862ff3163f8a92c66d))
- Merge pull request #2 from wilsonborba/codex/implement-public-proxy-for-local-api-vq4pn4

Allow public proxy allowlist and fall back to user auth on invalid admin key ([`c16c76d`](https://github.com/wilsonborba/api_for_apps/commit/c16c76d0178985e1de78d8c1ae14ccad2449d72e))
- Centralize Supabase session exchange ([`b0378a2`](https://github.com/wilsonborba/api_for_apps/commit/b0378a2f265072b69a741f004d2a18873583e22a))
- Add DAL Alembic migrations ([`230fecf`](https://github.com/wilsonborba/api_for_apps/commit/230fecf7453bc9f80cf5638467519f7b997eb461))
- Replace requirements with pyproject ([`e558f07`](https://github.com/wilsonborba/api_for_apps/commit/e558f07a78fe70a99ee401da039602f78328897f))
- Replace requirements with pyproject ([`92675b9`](https://github.com/wilsonborba/api_for_apps/commit/92675b99c32fdbc956471859797e988f87cde828))
- Adopt existing error-report table ([`24cc100`](https://github.com/wilsonborba/api_for_apps/commit/24cc100adcaccd29349e51f437d80428f4441fb3))
- Use Supabase server secret key ([`4040299`](https://github.com/wilsonborba/api_for_apps/commit/40402991857a107b06e638b2c216f51ca1bb0e6c))
- Preserve initiating app through OAuth ([`12424ff`](https://github.com/wilsonborba/api_for_apps/commit/12424ffc12c0d6c54ef1e7113dd17d569781438d))
- Restrict exchange to approved app origins ([`88235a1`](https://github.com/wilsonborba/api_for_apps/commit/88235a1e454e273ec21ad0f82445f2870c43eb51))
- Read Supabase password tokens from response root ([`e3cd5eb`](https://github.com/wilsonborba/api_for_apps/commit/e3cd5eb1bf1c9a53c6704ab252b10cf8cf23c352))
- Restore Redis session lookup in app proxy ([`a5f31df`](https://github.com/wilsonborba/api_for_apps/commit/a5f31df342c721cfa5ccd7b252f4162e9a3c2300))
- Expose Supabase password reset rejection ([`6bb3a0e`](https://github.com/wilsonborba/api_for_apps/commit/6bb3a0e800a2cd7e36963b15f0b3f2a2b55b99c6))
- Keep password reset provider detail server-side ([`a4de80b`](https://github.com/wilsonborba/api_for_apps/commit/a4de80b7a39dd31754d1f391364e72687c443395))
- Add public Certifications waitlist gateway ([`9dbb2b1`](https://github.com/wilsonborba/api_for_apps/commit/9dbb2b16d428af429b1765794bfd084b30e86c3d))
- Add cross-app support ticket system ([`f991bca`](https://github.com/wilsonborba/api_for_apps/commit/f991bca459a5abd29c1bc7abb54e05a75abd9872))
- Mount support router under /apps/{app}/v1/support ([`70a4661`](https://github.com/wilsonborba/api_for_apps/commit/70a4661956b89e9b64acca592ff70eb77a571a00))
- Single role-scoped support endpoint at /apps/support/v1 ([`a08d0e5`](https://github.com/wilsonborba/api_for_apps/commit/a08d0e52481f3a6fd18f92ea4a73ef3bd59982b3))
- Merge feature/support-fsm-attachments into feature/main ([`abcbab2`](https://github.com/wilsonborba/api_for_apps/commit/abcbab240bf1a511777194569464da6b94573a9d))
- Merge feature/support-admin-authorization into feature/main ([`989e479`](https://github.com/wilsonborba/api_for_apps/commit/989e4796576a0537d96b544e098c262dbea2edcb))
- Feature/19-cortex-proxy-attestation into feature/main ([`5ae7109`](https://github.com/wilsonborba/api_for_apps/commit/5ae7109421a126f65a842cd331f74f86d7bcdcca))
- Fix/21-register-cortex-exchange-app into feature/main ([`932879c`](https://github.com/wilsonborba/api_for_apps/commit/932879c8df2a9785bae83f5bb57b3f68beffb680))
- Merge branch 'feature/main' into development ([`b8201b3`](https://github.com/wilsonborba/api_for_apps/commit/b8201b3bd08093b3c830697e0d4dd9493776ab8d))

### Refactor

- *(auth)* Distinguish app context from exchange token ([`6e9a2cd`](https://github.com/wilsonborba/api_for_apps/commit/6e9a2cd55825080cd2bdd55451d8fe03a8dc17d0))
- *(auth)* Centralize Supabase session exchange ([`84a4429`](https://github.com/wilsonborba/api_for_apps/commit/84a44291d9db34fb3722850fd8ecee152b84a7ea))
- *(support)* Single role-scoped endpoint at /apps/support/v1 ([`d808ee8`](https://github.com/wilsonborba/api_for_apps/commit/d808ee8c7739a84beae094664ce303c76849ded9))

### Miscellaneous Tasks

- *(env)* Created initial env struct for api/middleware ([`bd4777f`](https://github.com/wilsonborba/api_for_apps/commit/bd4777f279f189970dd0f875a49ca5dd5118ec66))
- *(env)* Created initial route for testing ([`448cbe4`](https://github.com/wilsonborba/api_for_apps/commit/448cbe461c9cfef0c53c12c561176fd1d908db5d))
- *(docs)* Missed commit the changelog file ([`640fc7c`](https://github.com/wilsonborba/api_for_apps/commit/640fc7cfb56503ea836171e1c9c84be0a7eb2d38))
- *(release)* Adjusted the bash run application for prod and dev ([`21824d9`](https://github.com/wilsonborba/api_for_apps/commit/21824d92f541ea573d4c1029474c059a2182a87e))
- *(release)* Created a install bash script for systemctl service ([`0c32728`](https://github.com/wilsonborba/api_for_apps/commit/0c3272863d2872b344e36fed8db3da9562eafe94))
- *(runtime)* Configure gateway endpoints ([`eaf23a4`](https://github.com/wilsonborba/api_for_apps/commit/eaf23a4061bbe66f23d45ad0d53e5f6acf9a5bd5))
- *(runtime)* Merge gateway endpoint configuration ([`efecc90`](https://github.com/wilsonborba/api_for_apps/commit/efecc90f7c38023d7b578a5348c445f866708e54))
<!-- generated by git-cliff -->
