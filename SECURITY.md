# Security Policy

StrudelOffice processes user-controlled documents and must treat all imported content as untrusted.

## Reporting

Please report suspected vulnerabilities privately to the repository owner through GitHub's private vulnerability reporting feature where available. Do not publish exploit details before a fix is available.

## Security requirements

- Never execute macros, scripts or embedded executable content.
- Parse archives and XML with resource limits and safe parser settings.
- Prevent path traversal during archive extraction.
- Avoid external entity expansion and unsafe XML features.
- Validate links, image dimensions, embedded media and formula inputs.
- Keep dependencies updated and review advisories.
- Do not transmit document data or metadata over the network.
- Add regression tests for security fixes.
