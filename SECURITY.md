# Security Policy

Zebra-ZCL is a community-maintained Zclassic validator node, forked from
[Zebra](https://github.com/ZcashFoundation/zebra). It is **not** maintained by the Zcash
Foundation, and security reports should **not** be sent to the Zcash Foundation.

## Reporting a vulnerability

Please report security vulnerabilities privately via this repository's **GitHub Security
Advisories** ("Report a vulnerability" under the Security tab) at
<https://github.com/z-classic/zebra-zcl/security/advisories/new>, or by contacting the
maintainers through the channels listed in the repository, rather than opening a public issue.

Please include enough detail to reproduce the issue (affected version/commit, configuration,
and steps). We will acknowledge the report and work with you on a coordinated disclosure.

## Scope

This fork targets the Zclassic chain and reuses Zebra's networking, state, and
checkpoint-verification engine. If a vulnerability also affects upstream Zebra or other
downstream forks, we will make a good-faith effort to coordinate disclosure with the relevant
projects, following the principles of
<https://github.com/RD-Crypto-Spec/Responsible-Disclosure>.

## Note on validation scope

Zebra-ZCL performs checkpoint-based historical sync and does **not** currently perform full
live-tip semantic transaction validation for Zclassic (see [`docs/zclassic.md`](docs/zclassic.md)).
Keep this in mind when assessing the security properties of a deployment.
