# Security Policy

## Supported Versions

| Version | Supported |
| --- | --- |
| 0.1.x | yes |

## Reporting a Vulnerability

Please **do not** open a public issue for security problems.

Use GitHub's private vulnerability reporting:

1. Go to the repository's **Security** tab.
2. Click **Report a vulnerability**.
3. Describe the issue, affected version, and reproduction steps.

You can expect an acknowledgement within 72 hours and a status update within 7 days. Once a fix is ready, we will release a patched version and credit you in the release notes unless you prefer to stay anonymous.

## Self-update Safety

`hurt upgrade` only replaces the running binary after verifying the downloaded archive against the `SHA256SUMS` file published with the release. If the checksum file is missing or does not match, the upgrade aborts.
