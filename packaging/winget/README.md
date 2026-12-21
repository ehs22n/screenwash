# WinGet Publishing Setup

These templates follow the official `microsoft/winget-pkgs` schema (`1.6.0`) for a portable `.zip` installer.

## First-time submission

1. Push a tag (`git tag v0.1.0 && git push origin v0.1.0`). Wait for the `Release` GitHub Action to publish the `.zip` assets and `checksums.txt`.
2. Copy the SHA-256 hashes for `x86_64-pc-windows-msvc.zip` and `aarch64-pc-windows-msvc.zip` from `checksums.txt` into `InstallerSha256` inside `ehs22n.screenwash.installer.yaml`.
3. Validate locally with WinGet (Windows):
   ```powershell
   winget validate --manifest packaging\winget
   ```
4. Submit a PR to [microsoft/winget-pkgs](https://github.com/microsoft/winget-pkgs) under:
   `manifests/e/ehs22n/screenwash/0.1.0/`

## Automatic updates on every future release

After your first PR is merged:
1. Add a repository **Variable** named `WINGET_PACKAGE_ID` with value `ehs22n.screenwash`.
2. Add a repository **Secret** named `WINGET_TOKEN` (a fine-grained GitHub PAT with `public_repo` / fork-PR access).
3. Every future `v*` tag automatically triggers the `winget` job in `.github/workflows/release.yml` to submit the version update PR.
