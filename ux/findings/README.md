# Findings

One record per finding, `UXF-nnn.md`, with the header fields of the loop (`id`, `title`, `class`, `severity`,
`metric`, `status`, `found_by`, `found_on`, `evidence_recording`, `evidence_screenshot`, `evidence_lines`,
`regression_asset`) between two `---` lines. `website/ux/specs/findings.spec.ts` refuses a closed S1 or S2 record
without a regression asset. A finding whose gate fails today has an entry in `ux/known-failing.json`; its fix removes
the entry and closes the record.
