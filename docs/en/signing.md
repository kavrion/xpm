# Signed Repository Bootstrap and Keyring

This guide covers the signed `[x]`/native `.xp` repository, keyring setup and
signature troubleshooting. The canonical command reference is
[`CLI.md`](cli.md); configuration details are in
[`usage.md`](usage.md).

xpm verifies detached OpenPGP signatures through the system `gpg` binary and
the configured keyring/keyboxd. `sig_level` and `database_sig_level` control
`required` / `optional` / `never` enforcement, globally and per repository.
The production default is `required` for both (`database_sig_level` falls back
to `sig_level` when omitted); official Arch repositories set
`sig_level = "required"` and `database_sig_level = "optional"` because mirrors
publish signed packages but not `*.db.sig`.
Successful package verifications are cached in `<artifact>.sig.verified` and
reused while the package, signature and trust store are unchanged.

## Keyring resolution

The keyring directory resolves at runtime:
1. the configured `gpg_dir`, when it exists;
2. the native `/etc/xpm/gnupg`;
3. the configured value again (useful for the error message).

The Arch keyring at `/etc/pacman.d/gnupg` (`arch_keyring_dir`) is an additional
trust store: verification tries the xpm keyring first, then the Arch keyring
when it is present. The pacman local database remains an explicit
compatibility opt-in.

## Arch keyring and rotation

xpm keeps its native keyring in `/etc/xpm/gnupg` and accepts the Arch keyring
(`/etc/pacman.d/gnupg`, configurable with `arch_keyring_dir`) as an additional
trust store. Before `sync` and transactions, xpm exports public certificates
from the Arch keyring and imports them into its GnuPG home. Only public keys
are handled; private keys are never copied. If the rotation cannot write to
the keyring home, verification still tries both keyrings.

## Signed repository bootstrap

Install the published trusted keyring and switch the repository to `required`:

```bash
# System-wide keyring directory (must match gpg_dir in /etc/xpm.conf)
sudo install -d -m 755 /etc/xpm/gnupg

# Repository public keyring
sudo curl -fsSL \
    https://equislinux.github.io/x-repo/x/x86_64/trustedkeys.gpg \
    -o /etc/xpm/gnupg/trustedkeys.gpg

# Optional: keep the ASCII-armored public key for auditing
sudo curl -fsSL \
    https://equislinux.github.io/x-repo/x/x86_64/signing.pub \
    -o /etc/xpm/gnupg/signing.pub
```

Then set the global policy:

```toml
[options]
gpg_dir = "/etc/xpm/gnupg/"
arch_keyring_dir = "/etc/pacman.d/gnupg/"
sig_level = "required"
database_sig_level = "required"
```

Or override one repository:

```toml
[[repo]]
name = "x"
server = ["https://equislinux.github.io/x-repo/x/$arch"]
sig_level = "required"
```

## Key bootstrap checklist

Use this when consuming the X native `.xp` repository:

```bash
# 1) Keyring directory
sudo install -d -m 755 /etc/xpm/gnupg

# 2) Published keyring + public key
sudo curl -fsSL https://equislinux.github.io/x-repo/x/x86_64/trustedkeys.gpg \
    -o /etc/xpm/gnupg/trustedkeys.gpg
sudo curl -fsSL https://equislinux.github.io/x-repo/x/x86_64/signing.pub \
    -o /etc/xpm/gnupg/signing.pub

# 3) /etc/xpm.conf: x endpoint and required signatures
sudo tee /etc/xpm.conf >/dev/null <<'EOF'
[options]
root_dir = "/"
db_path = "/var/lib/xpm/"
cache_dir = "/var/cache/xpm/pkg/"
gpg_dir = "/etc/xpm/gnupg/"
sig_level = "required"
parallel_downloads = 10

[[repo]]
name = "x"
server = ["https://equislinux.github.io/x-repo/x/$arch"]
sig_level = "required"
EOF

# 4) Sync and install from the signed .xp repository
sudo xpm sync
sudo xpm install xpkg
```

## Signature troubleshooting

`signature required but could not be downloaded`
: Check that the package and database have a matching `.sig` in the
  `x/<arch>` endpoint.

`failed to load keyring` or `no certificates found in keyring`
: Confirm `gpg_dir` and the `trustedkeys.gpg` path in `/etc/xpm.conf`.

`signature is valid but key is unknown`
: Refresh `/etc/xpm/gnupg/trustedkeys.gpg` from the published endpoint and
  re-sync.

`Package not found`
: Confirm the repository URL is
  `https://equislinux.github.io/x-repo/x/$arch`, not the pacman endpoint under
  `/repo/<arch>`.

## See also

- [`CLI.md`](cli.md)
- [`usage.md`](usage.md) / [`usage.md`](../es/usage.md)
- [`signing.md`](../es/signing.md) (Spanish version)
- [`architecture.md`](architecture.md) (signature and keyring design)
- [`fetch-targets.md`](fetch-targets.md)
