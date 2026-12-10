# Changelog

Since we follow [Conventional
Commits](https://decisions.seedcase-project.org/why-conventional-commits/),
we're able to automatically create formal releases based on the commit messages.
The releases are also published to `crates.io` for package distribution and
Zenodo for easier discovery, archival, and citation purposes. We use
[Cocogitto](https://decisions.seedcase-project.org/why-semantic-release-with-cocogitto/)
to be able to automatically create these releases, which uses
[SemVar](https://semverdoc.org) as the version numbering scheme, and [Git
Cliff](https://decisions.seedcase-project.org/why-changelog-with-git-cliff/) to
generate the changelog based on the commit messages.

Because releases are created based on commit messages, a new release is created
quite often---sometimes several times in a day. This also means that any
individual release will not have many changes within it. Below is a list of the
releases we've made so far, along with what was changed within each release.

Commits from bots, like `dependabot` or `pre-commit-ci`, are not included in the
changelog.

## [0.19.0](https://github.com/seedcase-project/zen-do/compare/0.18.1..0.19.0) - 2026-12-10

### ✨ Features

- Add `description` attribute to `Metadata`
  [#362](https://github.com/seedcase-project/zen-do/pull/362) by
  [`@DanMazJen`](https://github.com/DanMazJen)
  ([88548a0](https://github.com/seedcase-project/zen-do/commit/88548a063f06ccc21e6f6bbcf7ba18d73c3b4640))

- Add `discard` command
  [#354](https://github.com/seedcase-project/zen-do/pull/354) by
  [`@fruvago`](https://github.com/fruvago)
  ([9dce3ad](https://github.com/seedcase-project/zen-do/commit/9dce3ad677934f8672e5806f8da8ac9639ebf88a))

### 📝 Documentation

- Consolidate and clarify definitions
  [#353](https://github.com/seedcase-project/zen-do/pull/353) by
  [`@joelostblom`](https://github.com/joelostblom)
  ([e483ac6](https://github.com/seedcase-project/zen-do/commit/e483ac64741d4ef00349251c78f59fb8bcbbf46f))

## [0.18.1](https://github.com/seedcase-project/zen-do/compare/0.18.0..0.18.1) - 2026-12-02

### ♻️ Refactor

- Remove `write_metadata()`, it's not used in `init`
  [#348](https://github.com/seedcase-project/zen-do/pull/348) by
  [`@joelostblom`](https://github.com/joelostblom)
  ([746d81c](https://github.com/seedcase-project/zen-do/commit/746d81ca0555ce8f27b6106174dcb4da525f957c))

## [0.18.0](https://github.com/seedcase-project/zen-do/compare/0.17.0..0.18.0) - 2026-12-02

### ✨ Features

- Add comments to `.zenodo.toml` using `init` command
  [#292](https://github.com/seedcase-project/zen-do/pull/292) by
  [`@DanMazJen`](https://github.com/DanMazJen)
  ([6caf318](https://github.com/seedcase-project/zen-do/commit/6caf318f44618fd3ad14a137ad69d4315000ee8e))

### 👷 CI/CD

- Use `on.push` to main for Prefix publishing
  [#352](https://github.com/seedcase-project/zen-do/pull/352) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([b8d6033](https://github.com/seedcase-project/zen-do/commit/b8d60338f5a15d541e87d0ab7badadff0c509373))

## [0.17.0](https://github.com/seedcase-project/zen-do/compare/0.16.0..0.17.0) - 2026-12-02

### ✨ Features

- Add `get_deposit()` to `Session`
  [#338](https://github.com/seedcase-project/zen-do/pull/338) by
  [`@signekb`](https://github.com/signekb)
  ([05d1dcb](https://github.com/seedcase-project/zen-do/commit/05d1dcbeedb169d7a01c71622d30e6532e5813fe))

### 📝 Documentation

- Clarify stdout of `update` and `publish` includes the URL
  [#336](https://github.com/seedcase-project/zen-do/pull/336) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([e646c2d](https://github.com/seedcase-project/zen-do/commit/e646c2d6b8e3e367e7d083bb597c663bec6e8699))

- Clarify which formats are synced to
  [#341](https://github.com/seedcase-project/zen-do/pull/341) by
  [`@joelostblom`](https://github.com/joelostblom)
  ([e863919](https://github.com/seedcase-project/zen-do/commit/e8639196300bfa9fe59ec8660de71594b1821b9e))

### 👷 CI/CD

- Move Prefix/conda release to separate workflow
  [#351](https://github.com/seedcase-project/zen-do/pull/351) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([de5c081](https://github.com/seedcase-project/zen-do/commit/de5c081b2709998967e7d77777207090d94f7d51))

### 👩‍💻 Miscellaneous

- Use correct PyPI package name in `pyproject.toml`
  [#350](https://github.com/seedcase-project/zen-do/pull/350) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([9c4983e](https://github.com/seedcase-project/zen-do/commit/9c4983ef712b39812c5fa1aaba5e680bd3777860))

## [0.16.0](https://github.com/seedcase-project/zen-do/compare/0.15.1..0.16.0) - 2026-12-01

### ✨ Features

- Add `set-version` [#320](https://github.com/seedcase-project/zen-do/pull/320)
  by [`@joelostblom`](https://github.com/joelostblom)
  ([6f86bae](https://github.com/seedcase-project/zen-do/commit/6f86bae6b3f2982954981bda28e85561d685de39))

### 📝 Documentation

- Update install instructions with pixi and script
  [#328](https://github.com/seedcase-project/zen-do/pull/328) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([2ed79c1](https://github.com/seedcase-project/zen-do/commit/2ed79c16f7429e1b7fd68a1ee2509992852a5ebb))

- Add Rust interface design for `update()`
  [#250](https://github.com/seedcase-project/zen-do/pull/250) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([c60698e](https://github.com/seedcase-project/zen-do/commit/c60698ef6ce291f626e2c5473f02d419a18cb6f8))

- Simplify text of `fig-alt` in Mermaid diagrams
  [#335](https://github.com/seedcase-project/zen-do/pull/335) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([e76cf96](https://github.com/seedcase-project/zen-do/commit/e76cf96e5a0574ed609e223c0f5ee78cb82beebd))

- Match library design entries and align docs
  [#337](https://github.com/seedcase-project/zen-do/pull/337) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([f16c759](https://github.com/seedcase-project/zen-do/commit/f16c7596310492dcaadaec2ddfda1a9939131516))

- Switch argument order in guide to match help
  [#339](https://github.com/seedcase-project/zen-do/pull/339) by
  [`@joelostblom`](https://github.com/joelostblom)
  ([3782363](https://github.com/seedcase-project/zen-do/commit/3782363c82371aa804cef579739395cf87fcbdf4))

### 💄 Styling

- Remove `inputs` Mermaid styling
  [#334](https://github.com/seedcase-project/zen-do/pull/334) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([28d15ec](https://github.com/seedcase-project/zen-do/commit/28d15ecfcddbdd9a57145d2e78eb16cc50e4f87a))

## [0.15.1](https://github.com/seedcase-project/zen-do/compare/0.15.0..0.15.1) - 2026-11-30

### ♻️ Refactor

- Use "draft" instead of "editable"
  [#330](https://github.com/seedcase-project/zen-do/pull/330) by
  [`@joelostblom`](https://github.com/joelostblom)
  ([19e6cd3](https://github.com/seedcase-project/zen-do/commit/19e6cd380043b2721a79a3431edcfd68ce13315c))

### 📝 Documentation

- Use correct number of Markdown headers
  [#326](https://github.com/seedcase-project/zen-do/pull/326) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([e6cad0c](https://github.com/seedcase-project/zen-do/commit/e6cad0cb785dcd262047bea5b36ab0787db01f41))

- Add Rust interface design for `publish()`
  [#249](https://github.com/seedcase-project/zen-do/pull/249) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([c72af8d](https://github.com/seedcase-project/zen-do/commit/c72af8ded50ee390ecce514ea4b8c0006b2fad8d))

### 👷 CI/CD

- Remove "on push", can only be reusable
  [#325](https://github.com/seedcase-project/zen-do/pull/325) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([9663408](https://github.com/seedcase-project/zen-do/commit/96634089f3b58e534c730bc8caba059b3403e7f8))

- Revert changes to `build-website.yml` to fix failure
  [#327](https://github.com/seedcase-project/zen-do/pull/327) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([2af0cdb](https://github.com/seedcase-project/zen-do/commit/2af0cdb38e516109c95372914a37a6f2697087ab))

## [0.15.0](https://github.com/seedcase-project/zen-do/compare/0.14.2..0.15.0) - 2026-11-27

### ✨ Features

- Add `sync()` to `.zenodo.json`
  [#299](https://github.com/seedcase-project/zen-do/pull/299) by
  [`@fruvago`](https://github.com/fruvago)
  ([2c52dbd](https://github.com/seedcase-project/zen-do/commit/2c52dbd5fe629d1c9e0c206f5bec4c6b26d9fef6))

- Add `Deposit` struct
  [#308](https://github.com/seedcase-project/zen-do/pull/308) by
  [`@signekb`](https://github.com/signekb)
  ([4ce2cb7](https://github.com/seedcase-project/zen-do/commit/4ce2cb7c82d4b18f91fa698fe45a4b936cf5b864))

- Add `Session` struct
  [#309](https://github.com/seedcase-project/zen-do/pull/309) by
  [`@signekb`](https://github.com/signekb)
  ([e225566](https://github.com/seedcase-project/zen-do/commit/e22556694e3c9ae0b6ea40e8aaa661a4d104cc53))

- Add `Session::new()` without `get_deposit()`
  [#316](https://github.com/seedcase-project/zen-do/pull/316) by
  [`@signekb`](https://github.com/signekb)
  ([a7f2f13](https://github.com/seedcase-project/zen-do/commit/a7f2f13863331b14ffb2bf689badf8b920f75dfd))

### ♻️ Refactor

- Ensure deterministic ordering of extra fields in `sync`
  [#315](https://github.com/seedcase-project/zen-do/pull/315) by
  [`@fruvago`](https://github.com/fruvago)
  ([8d36210](https://github.com/seedcase-project/zen-do/commit/8d36210e1a7bfdb4ae1ed78bfbd6995a83a4a062))

- Change variable name `METADATA-FILE` to `METADATA_PATH`
  [#317](https://github.com/seedcase-project/zen-do/pull/317) by
  [`@joelostblom`](https://github.com/joelostblom)
  ([8a254f5](https://github.com/seedcase-project/zen-do/commit/8a254f564e7958a706187fa7b2eb17f86e499ced))

- Add enum for `RelatedIdentifierRelation` to `RelatedIdentifier`
  [#305](https://github.com/seedcase-project/zen-do/pull/305) by
  [`@signekb`](https://github.com/signekb)
  ([3a765ea](https://github.com/seedcase-project/zen-do/commit/3a765eabedc58e047ed8556d34d753e9b62550b8))

### 📝 Documentation

- Add Rust interface design of `sync()`
  [#245](https://github.com/seedcase-project/zen-do/pull/245) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([d583f5f](https://github.com/seedcase-project/zen-do/commit/d583f5f283743ffa53169a370d3580ed773cfe73))

- Fix minor issues during edit review
  [#256](https://github.com/seedcase-project/zen-do/pull/256) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([700e886](https://github.com/seedcase-project/zen-do/commit/700e886806fe1dbd51e280d8619b88be728281ce))

- Add crates.io README badge
  [#297](https://github.com/seedcase-project/zen-do/pull/297) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([ef892d1](https://github.com/seedcase-project/zen-do/commit/ef892d156052ba0eb2a54e0aa7ce96d60d09f587))

- Add Rust interface design for `discard()`
  [#246](https://github.com/seedcase-project/zen-do/pull/246) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([27973b0](https://github.com/seedcase-project/zen-do/commit/27973b0c0d4f598bdcb7a3b4fb7663ca1e1ef8db))

- Fix typos throughout docs
  [#300](https://github.com/seedcase-project/zen-do/pull/300) by
  [`@joelostblom`](https://github.com/joelostblom)
  ([162c48e](https://github.com/seedcase-project/zen-do/commit/162c48e359f9f2d6cf499d918b9b1171f306a0c0))

- Add Joel to contributors
  [#310](https://github.com/seedcase-project/zen-do/pull/310) by
  [`@signekb`](https://github.com/signekb)
  ([882b524](https://github.com/seedcase-project/zen-do/commit/882b52406044e717fb8fd9f0f9471d381cad4696))

- Simplify sidebar management
  [#304](https://github.com/seedcase-project/zen-do/pull/304) by
  [`@joelostblom`](https://github.com/joelostblom)
  ([0ad5755](https://github.com/seedcase-project/zen-do/commit/0ad57554fd22bbd71665176d4b76e905a9db2dfc))

- Centralize installation instructions and add uv
  [#302](https://github.com/seedcase-project/zen-do/pull/302) by
  [`@joelostblom`](https://github.com/joelostblom)
  ([41441ba](https://github.com/seedcase-project/zen-do/commit/41441baf7c05efc9dc5877924c609ecbbf31879a))

- Add sync guide [#291](https://github.com/seedcase-project/zen-do/pull/291) by
  [`@fruvago`](https://github.com/fruvago)
  ([af16400](https://github.com/seedcase-project/zen-do/commit/af164009f3bbda9be3aa2aa85069fbc79b7e0727))

- Add Rust interface design for `get()`
  [#247](https://github.com/seedcase-project/zen-do/pull/247) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([a10f3e0](https://github.com/seedcase-project/zen-do/commit/a10f3e00ce229b2c3742b712d571a21882393c4b))

- Add Rust interface design for `list()`
  [#248](https://github.com/seedcase-project/zen-do/pull/248) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([e4d6439](https://github.com/seedcase-project/zen-do/commit/e4d64395bc33e7cd4a571934adcb44d71f36d9f8))

- Add guide for using `get` and `list`
  [#306](https://github.com/seedcase-project/zen-do/pull/306) by
  [`@DanMazJen`](https://github.com/DanMazJen)
  ([07bb7e0](https://github.com/seedcase-project/zen-do/commit/07bb7e0c5607ba28a0c4d2b8e2a6a5b2d10bbe99))

- Add guide to update Zenodo deposit
  [#307](https://github.com/seedcase-project/zen-do/pull/307) by
  [`@DanMazJen`](https://github.com/DanMazJen)
  ([8ef9599](https://github.com/seedcase-project/zen-do/commit/8ef9599585c8cb3ec032c648934c4521abfb937e))

### 👷 CI/CD

- Add publish to Prefix workflow
  [#294](https://github.com/seedcase-project/zen-do/pull/294) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([a72620d](https://github.com/seedcase-project/zen-do/commit/a72620dc7692b87026bdf43053b42867f0682d34))

- Add environment for PyPI publishing
  [#298](https://github.com/seedcase-project/zen-do/pull/298) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([9ce59b5](https://github.com/seedcase-project/zen-do/commit/9ce59b574b8d86fdc2ac475c2dbdc77a9f5b2de3))

- Build website on push and during release
  [#321](https://github.com/seedcase-project/zen-do/pull/321) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([27ae7db](https://github.com/seedcase-project/zen-do/commit/27ae7dbc8ed2d863b8d0119cde49b5fad8daf41e))

- Use `yq` to update `recipe.yaml` version
  [#322](https://github.com/seedcase-project/zen-do/pull/322) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([0a450d3](https://github.com/seedcase-project/zen-do/commit/0a450d3b2fefe509b693213ebfe9e720f7f35686))

- Use `sudo` to install `yq` in workflow
  [#323](https://github.com/seedcase-project/zen-do/pull/323) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([3a40b5b](https://github.com/seedcase-project/zen-do/commit/3a40b5bda5cf09528d3d1cb39cc15298a313a7b4))

- Use latest `yq` syntax
  [#324](https://github.com/seedcase-project/zen-do/pull/324) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([9a6806c](https://github.com/seedcase-project/zen-do/commit/9a6806cd385490b246dc39e641cba52e251c32bd))

### 👩‍💻 Miscellaneous

- Set explicit Cargo settings via `rust-toolchain.toml`
  [#295](https://github.com/seedcase-project/zen-do/pull/295) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([6db5752](https://github.com/seedcase-project/zen-do/commit/6db575238db4ad2d4b61927cace3e8a0047ac520))

- Remove deprecated `pyproject.toml` license classifier
  [#296](https://github.com/seedcase-project/zen-do/pull/296) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([6522d0f](https://github.com/seedcase-project/zen-do/commit/6522d0f173d43816c74a56712141471d164ac3e8))

- Add contents in guide for progression links
  [#301](https://github.com/seedcase-project/zen-do/pull/301) by
  [`@joelostblom`](https://github.com/joelostblom)
  ([c37a316](https://github.com/seedcase-project/zen-do/commit/c37a316921538c287b4f06dd96ed5977ad694dcb))

### ❤️ New contributors

- [`@joelostblom`](https://github.com/joelostblom) made their first contribution
  in [#317](https://github.com/seedcase-project/zen-do/pull/317)

## [0.14.2](https://github.com/seedcase-project/zen-do/compare/0.14.1..0.14.2) - 2026-11-10

### ♻️ Refactor

- Revise so `--to` in `sync` only takes one arg
  [#289](https://github.com/seedcase-project/zen-do/pull/289) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([74af730](https://github.com/seedcase-project/zen-do/commit/74af730e08f2bf538b0c2fb9518f3770dd161c4e))

### 📝 Documentation

- Clarify the purpose of `sync` to be one-way
  [#285](https://github.com/seedcase-project/zen-do/pull/285) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([ba9bc92](https://github.com/seedcase-project/zen-do/commit/ba9bc9249b7cea55a101522316a07ba42db86e69))

### 👩‍💻 Miscellaneous

- Allow CI to be triggered on GitHub release
  [#290](https://github.com/seedcase-project/zen-do/pull/290) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([29f0905](https://github.com/seedcase-project/zen-do/commit/29f09054e7c85c2c2c21588ee02701827b446214))

## [0.14.1](https://github.com/seedcase-project/zen-do/compare/0.14.0..0.14.1) - 2026-11-10

### ♻️ Refactor

- Rename `convert` to `sync`
  [#282](https://github.com/seedcase-project/zen-do/pull/282) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([372c9fe](https://github.com/seedcase-project/zen-do/commit/372c9fe1f2d20450b543bfbbd1b8d749dcccd951))

### 📝 Documentation

- Add header refs to CLI commands to link to
  [#253](https://github.com/seedcase-project/zen-do/pull/253) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([75dd914](https://github.com/seedcase-project/zen-do/commit/75dd914d9b4327879002823b562d37c7ff5dafcc))

- Add intro section to Rust library interface
  [#244](https://github.com/seedcase-project/zen-do/pull/244) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([3091307](https://github.com/seedcase-project/zen-do/commit/3091307c0d7d979d890135089953ebfc9ebc46c0))

- Add guide on publishing
  [#180](https://github.com/seedcase-project/zen-do/pull/180) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([6948ba7](https://github.com/seedcase-project/zen-do/commit/6948ba70247e9449206a89f4297ef846523c2f38))

- Clarify meaning of (draft) deposit in design docs
  [#233](https://github.com/seedcase-project/zen-do/pull/233) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([20980ae](https://github.com/seedcase-project/zen-do/commit/20980aed70b0036b06860cd6993e365a391f295b))

- Add `--yes` flag to CLI design
  [#254](https://github.com/seedcase-project/zen-do/pull/254) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([1e9fbd4](https://github.com/seedcase-project/zen-do/commit/1e9fbd4909c7d2768934365788b5af980c349bd7))

- Fix links and reformat LICENSE file
  [#284](https://github.com/seedcase-project/zen-do/pull/284) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([d57e92e](https://github.com/seedcase-project/zen-do/commit/d57e92ea5ad9659ee7dd246ec5fccabdd904292f))

### 💄 Styling

- Reformat various files
  [#283](https://github.com/seedcase-project/zen-do/pull/283) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([8fbef11](https://github.com/seedcase-project/zen-do/commit/8fbef11220ecc89cfb06412151ba5d2b4b2efeee))

### 👷 CI/CD

- Setup binary distributions on release workflow
  [#279](https://github.com/seedcase-project/zen-do/pull/279) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([49400fd](https://github.com/seedcase-project/zen-do/commit/49400fd3fead2cd3bfe49b95ff3fb9422029cc87))

- Add missing publish to crates workflow
  [#280](https://github.com/seedcase-project/zen-do/pull/280) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([8b440bd](https://github.com/seedcase-project/zen-do/commit/8b440bda7b0bf39bd81b749d16214f0f430e15ff))

- Add publish to PyPI workflow
  [#281](https://github.com/seedcase-project/zen-do/pull/281) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([6999825](https://github.com/seedcase-project/zen-do/commit/6999825af8647a2bdc22922a5fee9fbf8e58904c))

### 👩‍💻 Miscellaneous

- Fix `CHANGELOG` link in `_quarto.yml`, should be `md`
  [#232](https://github.com/seedcase-project/zen-do/pull/232) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([16abb71](https://github.com/seedcase-project/zen-do/commit/16abb71cedadb5370d9d89e9e28032e243d6d305))

- Upgrade pre-commit version
  [#257](https://github.com/seedcase-project/zen-do/pull/257) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([049a27d](https://github.com/seedcase-project/zen-do/commit/049a27d25def330ebcd8ada17fe65576d3c5df84))

- Remove no longer relevant Python files
  [#252](https://github.com/seedcase-project/zen-do/pull/252) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([393d246](https://github.com/seedcase-project/zen-do/commit/393d2465ce018c8e99bc897e79cd993e9f71d474))

## [0.14.0](https://github.com/seedcase-project/zen-do/compare/0.13.1..0.14.0) - 2026-10-30

### ✨ Features

- Add `ZendoId` type and `zendo_id` TOML field
  [#230](https://github.com/seedcase-project/zen-do/pull/230) by
  [`@DanMazJen`](https://github.com/DanMazJen)
  ([adda891](https://github.com/seedcase-project/zen-do/commit/adda89175d6a22a8f50a645000563bbeee8fc71d))

### 📝 Documentation

- Use of `zendo_id` in `.zenodo.toml`
  [#231](https://github.com/seedcase-project/zen-do/pull/231) by
  [`@DanMazJen`](https://github.com/DanMazJen)
  ([542059e](https://github.com/seedcase-project/zen-do/commit/542059e8084698fcb7ab574f5dd5cbb2c3c95d09))

## [0.13.1](https://github.com/seedcase-project/zen-do/compare/0.13.0..0.13.1) - 2026-10-15

### ♻️ Refactor

- Convert `get_token()` to Rust
  [#223](https://github.com/seedcase-project/zen-do/pull/223) by
  [`@signekb`](https://github.com/signekb)
  ([95837ea](https://github.com/seedcase-project/zen-do/commit/95837ea117daa06cfca3b0bb2ed6c6f78f112bd2))

## [0.13.0](https://github.com/seedcase-project/zen-do/compare/0.12.2..0.13.0) - 2026-10-13

### ✨ Features

- Add `init` command [#220](https://github.com/seedcase-project/zen-do/pull/220)
  by [`@DanMazJen`](https://github.com/DanMazJen)
  ([84d7a73](https://github.com/seedcase-project/zen-do/commit/84d7a7319484e9765987ad0c9e52c46233130bf6))

### 📝 Documentation

- Add landing page [#193](https://github.com/seedcase-project/zen-do/pull/193)
  by [`@DanMazJen`](https://github.com/DanMazJen)
  ([5509d1b](https://github.com/seedcase-project/zen-do/commit/5509d1b0232a3e5fbd24d592e28b39f7af9a4d5f))

- "Rust" -> "Python" when describing `pyproject.toml`
  [#225](https://github.com/seedcase-project/zen-do/pull/225) by
  [`@signekb`](https://github.com/signekb)
  ([943a630](https://github.com/seedcase-project/zen-do/commit/943a630faf272d5f0ec0af64751eb7fada11bac8))

### 👷 CI/CD

- Fix if condition to release to crates.io only on changes
  [#218](https://github.com/seedcase-project/zen-do/pull/218) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([97952e8](https://github.com/seedcase-project/zen-do/commit/97952e804d2dd2395e241c6d6fab4633d23d63df))

### 👩‍💻 Miscellaneous

- Reduce keyword to less than 20 (max)
  [#217](https://github.com/seedcase-project/zen-do/pull/217) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([8df152b](https://github.com/seedcase-project/zen-do/commit/8df152b8300d3d148ab3f60e4b61ccbcec73ba91))

- Update contributor list
  [#221](https://github.com/seedcase-project/zen-do/pull/221) by
  [`@DanMazJen`](https://github.com/DanMazJen)
  ([ab8e340](https://github.com/seedcase-project/zen-do/commit/ab8e34031021ae1d1c64d8e00a45904091372588))

## [0.12.2](https://github.com/seedcase-project/zen-do/compare/0.12.1..0.12.2) - 2026-10-06

### ♻️ Refactor

- Move Python `example_metadata()` into Rust
  [#169](https://github.com/seedcase-project/zen-do/pull/169) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([b659190](https://github.com/seedcase-project/zen-do/commit/b659190a5290e733c0226cc6602b6dd1fad1ae32))

### 👩‍💻 Miscellaneous

- Update `Cargo.lock` after updating version during release
  [#216](https://github.com/seedcase-project/zen-do/pull/216) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([3ec7442](https://github.com/seedcase-project/zen-do/commit/3ec7442b2fb8ec177a99e7ebecd64de62a8011e3))

## [0.12.1](https://github.com/seedcase-project/zen-do/compare/0.12.0..0.12.1) - 2026-10-06

### ♻️ Refactor

- Set up CLI command structs
  [#168](https://github.com/seedcase-project/zen-do/pull/168) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([97f105c](https://github.com/seedcase-project/zen-do/commit/97f105c46745db076f35830a82692f7434a92980))

### 📝 Documentation

- Add overview page [#194](https://github.com/seedcase-project/zen-do/pull/194)
  by [`@DanMazJen`](https://github.com/DanMazJen)
  ([02ee016](https://github.com/seedcase-project/zen-do/commit/02ee016f79d347d4d335c11f55445e1b8792e437))

### 👩‍💻 Miscellaneous

- Ignore typos in CHANGELOG, lots of false positives
  [#215](https://github.com/seedcase-project/zen-do/pull/215) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([01f3557](https://github.com/seedcase-project/zen-do/commit/01f355721b864c768d9893b944e63004c561de7c))

## [0.12.0](https://github.com/seedcase-project/zen-do/compare/0.11.0..0.12.0) - 2026-10-06

### ✨ Features

- Include error reason in API error
  [#76](https://github.com/seedcase-project/zen-do/pull/76) by
  [`@fruvago`](https://github.com/fruvago)
  ([5eb63fe](https://github.com/seedcase-project/zen-do/commit/5eb63fe62f45ab0a0b1c32ecf0ac4a417fec114c))

- Implement CLI list [#85](https://github.com/seedcase-project/zen-do/pull/85)
  by [`@fruvago`](https://github.com/fruvago)
  ([c8fa83b](https://github.com/seedcase-project/zen-do/commit/c8fa83b15f30eb539c97a65d19de911898e4011c))

- Add `init` CLI command
  [#91](https://github.com/seedcase-project/zen-do/pull/91) by
  [`@fruvago`](https://github.com/fruvago)
  ([80b0591](https://github.com/seedcase-project/zen-do/commit/80b0591731ad711d0757f8e0d20923131bc0f46f))

- Add `get` CLI command
  [#88](https://github.com/seedcase-project/zen-do/pull/88) by
  [`@fruvago`](https://github.com/fruvago)
  ([0445e5a](https://github.com/seedcase-project/zen-do/commit/0445e5a171e6af4b18f22c66987a329b5e609c38))

### ♻️ Refactor

- Move metadata checks to metadata class
  [#82](https://github.com/seedcase-project/zen-do/pull/82) by
  [`@fruvago`](https://github.com/fruvago)
  ([9114109](https://github.com/seedcase-project/zen-do/commit/9114109f96d6744879dfb4ead78863857dbbc96a))

- Use toml metadata file
  [#84](https://github.com/seedcase-project/zen-do/pull/84) by
  [`@fruvago`](https://github.com/fruvago)
  ([991cbc9](https://github.com/seedcase-project/zen-do/commit/991cbc985d04cc34e1d44ae9fa03de45f79aa068))

- Expose individual errors in error message from API
  [#132](https://github.com/seedcase-project/zen-do/pull/132) by
  [`@fruvago`](https://github.com/fruvago)
  ([67b500f](https://github.com/seedcase-project/zen-do/commit/67b500fb8e1650232145b2cca427fb09612f5c51))

- Move metadata into Rust
  [#147](https://github.com/seedcase-project/zen-do/pull/147) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([d89f093](https://github.com/seedcase-project/zen-do/commit/d89f093cda3ef7273d8ca2a51d460905f4c70193))

- Convert read and write metadata into Rust
  [#166](https://github.com/seedcase-project/zen-do/pull/166) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([a49b328](https://github.com/seedcase-project/zen-do/commit/a49b32866b071004d7cca0f4b7291962b0833bd6))

### 📝 Documentation

- Remove broken badge
  [#129](https://github.com/seedcase-project/zen-do/pull/129) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([640f14b](https://github.com/seedcase-project/zen-do/commit/640f14b4d5a0b0409d2646d3ed0014d9f8181312))

- Add `discard` interface design
  [#136](https://github.com/seedcase-project/zen-do/pull/136) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([bae3dde](https://github.com/seedcase-project/zen-do/commit/bae3dde33770a95ae09109bd5f8781a26ff942cc))

- Add interface design for `update`
  [#134](https://github.com/seedcase-project/zen-do/pull/134) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([839fe58](https://github.com/seedcase-project/zen-do/commit/839fe589b367cd21b30a50562bf695a2b6c78cf2))

- Add design interface for `publish`
  [#135](https://github.com/seedcase-project/zen-do/pull/135) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([d85a144](https://github.com/seedcase-project/zen-do/commit/d85a1446ad3d73ecaa259b48911427ac62d0f30f))

- Correct small grammar and spelling issues
  [#130](https://github.com/seedcase-project/zen-do/pull/130) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([a33f922](https://github.com/seedcase-project/zen-do/commit/a33f9220c64972fce5d9061399decd51abc09b9c))

- Update community health docs from template
  [#124](https://github.com/seedcase-project/zen-do/pull/124) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([65df0c4](https://github.com/seedcase-project/zen-do/commit/65df0c41810ba9d9e4b7c2905720632205a70bae))

- Edit minor grammar and spelling issues
  [#144](https://github.com/seedcase-project/zen-do/pull/144) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([8cc4523](https://github.com/seedcase-project/zen-do/commit/8cc45237698ffd0f96a7f9c45edfe2629894f1e1))

- Add requirement to install from crates.io or uv
  [#175](https://github.com/seedcase-project/zen-do/pull/175) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([8f8581c](https://github.com/seedcase-project/zen-do/commit/8f8581cecc24c76541b8492ce5b581e4564981f2))

- Match guide page with other packages
  [#181](https://github.com/seedcase-project/zen-do/pull/181) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([cb6f0bb](https://github.com/seedcase-project/zen-do/commit/cb6f0bbc9f01b1593141e1b43af4cd5f8fb9a1e7))

- Switch to Fru's name
  [#187](https://github.com/seedcase-project/zen-do/pull/187) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([9708599](https://github.com/seedcase-project/zen-do/commit/97085993f7eb05351b94df30d60a8f2759bb562b))

- Add installation guide
  [#145](https://github.com/seedcase-project/zen-do/pull/145) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([4feedc7](https://github.com/seedcase-project/zen-do/commit/4feedc737f373e5fc8756d39a3e4743736a10fde))

- Change rumdl URL, Lychee started flagging it
  [#195](https://github.com/seedcase-project/zen-do/pull/195) by
  [`@DanMazJen`](https://github.com/DanMazJen)
  ([433c902](https://github.com/seedcase-project/zen-do/commit/433c9021c137cc12d16c6cabaa6c8346322f3995))

- Update contributor list with Daniel and Signe
  [#207](https://github.com/seedcase-project/zen-do/pull/207) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([fe077e7](https://github.com/seedcase-project/zen-do/commit/fe077e743303e6e5c47156642f216f924c2d394e))

- Replace "Python" with "Rust" in doc files
  [#206](https://github.com/seedcase-project/zen-do/pull/206) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([a73fa8d](https://github.com/seedcase-project/zen-do/commit/a73fa8de101a84fc650c5ee81d21e01e44458bd6))

- Move TOML motivation to Inputs page
  [#208](https://github.com/seedcase-project/zen-do/pull/208) by
  [`@signekb`](https://github.com/signekb)
  ([0d3c40a](https://github.com/seedcase-project/zen-do/commit/0d3c40ad52973273d79f6486a474d713a015fb84))

- Add navbar title [#209](https://github.com/seedcase-project/zen-do/pull/209)
  by [`@signekb`](https://github.com/signekb)
  ([1da2bf6](https://github.com/seedcase-project/zen-do/commit/1da2bf60be032418e836cf6aa4067469a422d589))

### 💄 Styling

- Update Quarto theme
  [#128](https://github.com/seedcase-project/zen-do/pull/128) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([571f326](https://github.com/seedcase-project/zen-do/commit/571f3261f57dc9753254b5f4689b3bedb6717468))

- Update Quarto theme
  [#188](https://github.com/seedcase-project/zen-do/pull/188) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([431386f](https://github.com/seedcase-project/zen-do/commit/431386fee1c90a7d642279294f873fba4f24d180))

- Reformat Markdown [#196](https://github.com/seedcase-project/zen-do/pull/196)
  by [`@DanMazJen`](https://github.com/DanMazJen)
  ([ba9694a](https://github.com/seedcase-project/zen-do/commit/ba9694ae98656ba8f708edc489198b438785523b))

### 🧪 Tests

- Add publish integration test
  [#143](https://github.com/seedcase-project/zen-do/pull/143) by
  [`@fruvago`](https://github.com/fruvago)
  ([1e41410](https://github.com/seedcase-project/zen-do/commit/1e4141052fccf4ab0034a25017400500c6aa2c42))

### 👷 CI/CD

- Update to Rust workflows from template
  [#126](https://github.com/seedcase-project/zen-do/pull/126) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([d64da20](https://github.com/seedcase-project/zen-do/commit/d64da203febd77c799e2f21466539582f02c63aa))

- Switch to using product project board
  [#189](https://github.com/seedcase-project/zen-do/pull/189) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([0dc2f22](https://github.com/seedcase-project/zen-do/commit/0dc2f223892725b23a3b189e118eac57d4e9bf47))

- Add workflow to release to crates.io
  [#204](https://github.com/seedcase-project/zen-do/pull/204) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([6dde569](https://github.com/seedcase-project/zen-do/commit/6dde569857e94c50e0cb178959a69862ee1d6a4d))

- Install `cargo-edit` in release workflow
  [#214](https://github.com/seedcase-project/zen-do/pull/214) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([6cdd127](https://github.com/seedcase-project/zen-do/commit/6cdd127d9cc2d979ef80863f2aac16768cd68b9e))

### 👩‍💻 Miscellaneous

- Update Python package dependencies
  [#122](https://github.com/seedcase-project/zen-do/pull/122) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([8574015](https://github.com/seedcase-project/zen-do/commit/8574015ba09e9beb82a019bcd3f6cfe540fc9f2a))

- Switch to building a Rust package
  [#123](https://github.com/seedcase-project/zen-do/pull/123) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([ebe7b4a](https://github.com/seedcase-project/zen-do/commit/ebe7b4a97466ea310c169a182407f4e3df6aa338))

- Update DevEx files from template for Rust packages
  [#125](https://github.com/seedcase-project/zen-do/pull/125) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([e920922](https://github.com/seedcase-project/zen-do/commit/e920922d2b132267f561aa5f17d7e0b933d90e10))

- Remove Python config files
  [#127](https://github.com/seedcase-project/zen-do/pull/127) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([62c6eb3](https://github.com/seedcase-project/zen-do/commit/62c6eb33a89ecc5e85c8a3217cc5f2c4a01c414c))

- Add `publish` Python CLI command
  [#133](https://github.com/seedcase-project/zen-do/pull/133) by
  [`@fruvago`](https://github.com/fruvago)
  ([b0301ee](https://github.com/seedcase-project/zen-do/commit/b0301ee37dea5e36ca4544069f1eb46414f7eb6c))

- Include all files to be rendered, but ignore `targets/`
  [#146](https://github.com/seedcase-project/zen-do/pull/146) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([9efc68a](https://github.com/seedcase-project/zen-do/commit/9efc68a584f21161ad966cd92cf6e208795a9c68))

- Ignore XML files when checking URLs
  [#174](https://github.com/seedcase-project/zen-do/pull/174) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([4a0cc8c](https://github.com/seedcase-project/zen-do/commit/4a0cc8cda178a0ad2b6a80b8e9c004275063eb46))

- Fix CODEOWNERS team
  [#173](https://github.com/seedcase-project/zen-do/pull/173) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([d88d492](https://github.com/seedcase-project/zen-do/commit/d88d4926f949a34dc59ab2b221de76895fb78889))

- Remove `license-file` from `Cargo.toml`, was Clippy warning
  [#148](https://github.com/seedcase-project/zen-do/pull/148) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([a9f6a0b](https://github.com/seedcase-project/zen-do/commit/a9f6a0b5c77cfca34891af946891e4c27ea1fd6a))

- Warn on `unwrap()` use, not good practice to use
  [#170](https://github.com/seedcase-project/zen-do/pull/170) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([287eb07](https://github.com/seedcase-project/zen-do/commit/287eb072d50fa1d20ac5f69ac000e00d520c0c1d))

- Set pedantic as `Cargo.toml` option, not via CLI
  [#171](https://github.com/seedcase-project/zen-do/pull/171) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([3416fc2](https://github.com/seedcase-project/zen-do/commit/3416fc245a85a51ec271d6198c69753676fe24a2))

- Switch `CODEOWNER` to new team
  [#197](https://github.com/seedcase-project/zen-do/pull/197) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([8e12431](https://github.com/seedcase-project/zen-do/commit/8e124314b5397f91d288b60d4da8f0148d8fee6c))

- Fix so `qmd` and `md` *not* in `target/` are rendered
  [#203](https://github.com/seedcase-project/zen-do/pull/203) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([9b42260](https://github.com/seedcase-project/zen-do/commit/9b422609a7e66fbdd6ce9088fb02cec9cf08f471))

- Remove Python specific setting files
  [#205](https://github.com/seedcase-project/zen-do/pull/205) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([004014d](https://github.com/seedcase-project/zen-do/commit/004014da2ecac6f134e9844141d6168a3ca70a22))

- Commit `Cargo.toml` during release process
  [#212](https://github.com/seedcase-project/zen-do/pull/212) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([7bb30cc](https://github.com/seedcase-project/zen-do/commit/7bb30ccbc701d51e9c743a56f06bf842f4466a49))

- Use `_` and not `-` for Clippy lint setting
  [#211](https://github.com/seedcase-project/zen-do/pull/211) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([aa7be32](https://github.com/seedcase-project/zen-do/commit/aa7be32a6c75f076bb97403293aadb3ab673f935))

- Add `format-justfile` recipe to justfile
  [#213](https://github.com/seedcase-project/zen-do/pull/213) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([13e09fc](https://github.com/seedcase-project/zen-do/commit/13e09fc5d4d0f113ce7ecf9d621e10976bb7b1e6))

### ❤️ New contributors

- [`@signekb`](https://github.com/signekb) made their first contribution in
  [#209](https://github.com/seedcase-project/zen-do/pull/209)

- [`@DanMazJen`](https://github.com/DanMazJen) made their first contribution in
  [#195](https://github.com/seedcase-project/zen-do/pull/195)

## [0.9.6](https://github.com/seedcase-project/zen-do/compare/0.9.5..0.9.6) - 2026-04-30

### ♻️ Refactor

- Reorganise files [#87](https://github.com/seedcase-project/zen-do/pull/87) by
  [`@fruvago`](https://github.com/fruvago)
  ([09b1270](https://github.com/seedcase-project/zen-do/commit/09b12701660fbdeee86ae0af98eccf69b1d5d05c))

## [0.9.5](https://github.com/seedcase-project/zen-do/compare/0.9.4..0.9.5) - 2026-04-28

### ♻️ Refactor

- Return JSON from Zenodo client
  [#83](https://github.com/seedcase-project/zen-do/pull/83) by
  [`@fruvago`](https://github.com/fruvago)
  ([901d0c1](https://github.com/seedcase-project/zen-do/commit/901d0c1755aea7825a571a89c39dfcf4a80a22ad))

### 🧪 Tests

- Always mock keyring in tests
  [#81](https://github.com/seedcase-project/zen-do/pull/81) by
  [`@fruvago`](https://github.com/fruvago)
  ([f90a702](https://github.com/seedcase-project/zen-do/commit/f90a702dc9a8ba7e86f54dc7f830c202357fb79d))

### 👩‍💻 Miscellaneous

- Setup so website gets built
  [#67](https://github.com/seedcase-project/zen-do/pull/67) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([57c0e34](https://github.com/seedcase-project/zen-do/commit/57c0e348a22efba15a84f8222c80bc1ef69a15da))

## [0.9.4](https://github.com/seedcase-project/zen-do/compare/0.9.3..0.9.4) - 2026-04-24

### ♻️ Refactor

- `ZenodoDepositState` to enum, not literal
  [#65](https://github.com/seedcase-project/zen-do/pull/65) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([dba2021](https://github.com/seedcase-project/zen-do/commit/dba2021ba801131f51cac5c5b82cbbad9ea0e347))

## [0.9.3](https://github.com/seedcase-project/zen-do/compare/0.9.2..0.9.3) - 2026-04-24

### ♻️ Refactor

- Switch to use Soil functionals
  [#80](https://github.com/seedcase-project/zen-do/pull/80) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([94065b2](https://github.com/seedcase-project/zen-do/commit/94065b28941140fcb5048b338edb89ecabde4531))

### 📝 Documentation

- Interface design for `convert`
  [#63](https://github.com/seedcase-project/zen-do/pull/63) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([6dcd47c](https://github.com/seedcase-project/zen-do/commit/6dcd47c16900d94b57e7c13feea07e4e372fca28))

## [0.9.2](https://github.com/seedcase-project/zen-do/compare/0.9.1..0.9.2) - 2026-04-24

### ♻️ Refactor

- Improve look of CLI by using our Soil theme
  [#68](https://github.com/seedcase-project/zen-do/pull/68) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([28ecab1](https://github.com/seedcase-project/zen-do/commit/28ecab14002c522c2de3e6b1360be62aa5ac8c16))

### 👩‍💻 Miscellaneous

- Update Quarto theme [#79](https://github.com/seedcase-project/zen-do/pull/79)
  by [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([3ec8bb7](https://github.com/seedcase-project/zen-do/commit/3ec8bb7ac282b0eef45cfa5c72bb9e1f95c2aba7))

## [0.9.1](https://github.com/seedcase-project/zen-do/compare/0.9.0..0.9.1) - 2026-04-20

### ♻️ Refactor

- Rename from `Record` to `Deposit`
  [#64](https://github.com/seedcase-project/zen-do/pull/64) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([ab97f30](https://github.com/seedcase-project/zen-do/commit/ab97f307f08f8bf5eb1d64394fe8169810000e9c))

## [0.9.0](https://github.com/seedcase-project/zen-do/compare/0.8.0..0.9.0) - 2026-04-20

### ✨ Features

- Add `new_version()` [#35](https://github.com/seedcase-project/zen-do/pull/35)
  by [`@fruvago`](https://github.com/fruvago)
  ([f94f8ac](https://github.com/seedcase-project/zen-do/commit/f94f8ac2b7af3b4e85bd3eae71898c2435a1155f))

## [0.8.0](https://github.com/seedcase-project/zen-do/compare/0.6.1..0.8.0) - 2026-04-17

### ✨ Features

- Add `get_token()` [#59](https://github.com/seedcase-project/zen-do/pull/59) by
  [`@fruvago`](https://github.com/fruvago)
  ([94d86a9](https://github.com/seedcase-project/zen-do/commit/94d86a97cd66a2d2fb1c4db6e3c7f06f9312d870))

- Add `update_metadata()`
  [#34](https://github.com/seedcase-project/zen-do/pull/34) by
  [`@fruvago`](https://github.com/fruvago)
  ([da634df](https://github.com/seedcase-project/zen-do/commit/da634dfb10c74dc46b05cbd6b9d7842bacddaed0))

### ♻️ Refactor

- Remove unused/out-dated functions
  [#66](https://github.com/seedcase-project/zen-do/pull/66) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([4dd0976](https://github.com/seedcase-project/zen-do/commit/4dd097663761ad6a7fefc77740c93a3e2c89fa1e))

### 📝 Documentation

- Clarify multi-deposit repos and the input metadata files
  [#56](https://github.com/seedcase-project/zen-do/pull/56) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([e29c190](https://github.com/seedcase-project/zen-do/commit/e29c1907a191bd36bdcc34ad46b891a4a91ddf9f))

- Interface design of `get()`
  [#55](https://github.com/seedcase-project/zen-do/pull/55) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([2df8c07](https://github.com/seedcase-project/zen-do/commit/2df8c070c350867d249ab80cfc3a86dc0ca850d7))

- Interface design for `list()`
  [#53](https://github.com/seedcase-project/zen-do/pull/53) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([8702a42](https://github.com/seedcase-project/zen-do/commit/8702a4292cd29e1dbb3ae6a63390a3cdde672a5b))

## [0.6.1](https://github.com/seedcase-project/zen-do/compare/0.6.0..0.6.1) - 2026-04-15

### ♻️ Refactor

- Use new URN format [#58](https://github.com/seedcase-project/zen-do/pull/58)
  by [`@fruvago`](https://github.com/fruvago)
  ([db5a4a7](https://github.com/seedcase-project/zen-do/commit/db5a4a778e5b1f9b4ef62dcf136f77a99db28d4b))

### 📝 Documentation

- Describe interface's input and output
  [#46](https://github.com/seedcase-project/zen-do/pull/46) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([e806d91](https://github.com/seedcase-project/zen-do/commit/e806d91cb27fa1872bb2a87da3173f4ca9a946fb))

- Fix link to interface landing page
  [#51](https://github.com/seedcase-project/zen-do/pull/51) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([d2e2c2e](https://github.com/seedcase-project/zen-do/commit/d2e2c2e55090c1b0a2a974ed28547531e615a671))

- Interface design for `init()`
  [#52](https://github.com/seedcase-project/zen-do/pull/52) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([ee632ea](https://github.com/seedcase-project/zen-do/commit/ee632eae33250ee78a007ebf208cbd679bacfe4d))

- Explain the URN ID and why we need it
  [#50](https://github.com/seedcase-project/zen-do/pull/50) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([719c673](https://github.com/seedcase-project/zen-do/commit/719c673cefa893f73d9740c72c4941e148285423))

### 💄 Styling

- Ran Markdown formatter
  [#54](https://github.com/seedcase-project/zen-do/pull/54) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([035e3c4](https://github.com/seedcase-project/zen-do/commit/035e3c44000e17c707d259bf1f8001fed068478c))

### 👷 CI/CD

- Comment out publish to pypi for now
  [#48](https://github.com/seedcase-project/zen-do/pull/48) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([c2345c2](https://github.com/seedcase-project/zen-do/commit/c2345c24aae505c33e2e25a55d8990a80ff9c033))

### 👩‍💻 Miscellaneous

- Split out quartodoc step with render step
  [#49](https://github.com/seedcase-project/zen-do/pull/49) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([556fa73](https://github.com/seedcase-project/zen-do/commit/556fa73a57ef9fd2fd9d7ebec5e717f83c71c0bd))

- Don't check URLs in some Python files
  [#47](https://github.com/seedcase-project/zen-do/pull/47) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([d0a2b1b](https://github.com/seedcase-project/zen-do/commit/d0a2b1bd66118b8fbbb57962bad0a059712695ff))

### ❤️ New contributors

- `@pre-commit-ci[bot]` started making automated contributions

## [0.6.0](https://github.com/seedcase-project/zen-do/compare/0.5.0..0.6.0) - 2026-04-08

### ✨ Features

- Handle draft records [#29](https://github.com/seedcase-project/zen-do/pull/29)
  by [`@fruvago`](https://github.com/fruvago)
  ([815b527](https://github.com/seedcase-project/zen-do/commit/815b52727c485b77ed96d34ba6c2b1f8641aade3))

## [0.5.0](https://github.com/seedcase-project/zen-do/compare/0.4.1..0.5.0) - 2026-04-08

### ✨ Features

- Add `upload_file()` [#31](https://github.com/seedcase-project/zen-do/pull/31)
  by [`@fruvago`](https://github.com/fruvago)
  ([3ca1884](https://github.com/seedcase-project/zen-do/commit/3ca1884c0f258efc167faa61aa53606c110dea55))

### 📝 Documentation

- Architecture docs for zen-do
  [#7](https://github.com/seedcase-project/zen-do/pull/7) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([96e18d0](https://github.com/seedcase-project/zen-do/commit/96e18d07d06575dc1033b27cb266cd4bd9ecb41d))

## [0.4.1](https://github.com/seedcase-project/zen-do/compare/0.4.0..0.4.1) - 2026-04-07

### ♻️ Refactor

- Use URN as ID [#33](https://github.com/seedcase-project/zen-do/pull/33) by
  [`@fruvago`](https://github.com/fruvago)
  ([29bcfb4](https://github.com/seedcase-project/zen-do/commit/29bcfb4f077b36bcac580305e1958a912c9f1780))

## [0.4.0](https://github.com/seedcase-project/zen-do/compare/0.3.0..0.4.0) - 2026-04-07

### ✨ Features

- Add `create_record` [#30](https://github.com/seedcase-project/zen-do/pull/30)
  by [`@fruvago`](https://github.com/fruvago)
  ([cc6800b](https://github.com/seedcase-project/zen-do/commit/cc6800be85ff2817f128c85529d2c4cfcb14d478))

## [0.3.0](https://github.com/seedcase-project/zen-do/compare/0.2.0..0.3.0) - 2026-03-25

### ✨ Features

- Add `publish` [#32](https://github.com/seedcase-project/zen-do/pull/32) by
  [`@fruvago`](https://github.com/fruvago)
  ([517d806](https://github.com/seedcase-project/zen-do/commit/517d806104c16fa047b66b52c27817f79edeac03))

## [0.2.0] - 2026-03-23

### ✨ Features

- Move existing code from old repo
  [#28](https://github.com/seedcase-project/zen-do/pull/28) by
  [`@fruvago`](https://github.com/fruvago)
  ([a459eae](https://github.com/seedcase-project/zen-do/commit/a459eae01e3ad6b5059770afa198eba7078c25ba))

### 📝 Documentation

- Purpose and requirements for zen-do
  [#6](https://github.com/seedcase-project/zen-do/pull/6) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([8f4b629](https://github.com/seedcase-project/zen-do/commit/8f4b629c4d3908760c1e90acedcfef95d4970f89))

### 💄 Styling

- Ran Markdown formatter [#5](https://github.com/seedcase-project/zen-do/pull/5)
  by [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([d6491ce](https://github.com/seedcase-project/zen-do/commit/d6491ce6c49dfe84a3bfee0bb7d26cdbfbb680f4))

### 👩‍💻 Miscellaneous

- Start of project by [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([678055b](https://github.com/seedcase-project/zen-do/commit/678055ba87907a7e385cf74c3834fe4107f9fe2d))

- Add Netlify ID [#4](https://github.com/seedcase-project/zen-do/pull/4) by
  [`@lwjohnst86`](https://github.com/lwjohnst86)
  ([27e903d](https://github.com/seedcase-project/zen-do/commit/27e903d7e306ec4aac1b804f38463352aa6d47d2))

### ❤️ New contributors

- `@github-actions[bot]` started making automated contributions

- [`@fruvago`](https://github.com/fruvago) made their first contribution in
  [#28](https://github.com/seedcase-project/zen-do/pull/28)

- [`@lwjohnst86`](https://github.com/lwjohnst86) made their first contribution
  in [#6](https://github.com/seedcase-project/zen-do/pull/6)

- `@dependabot[bot]` started making automated contributions
