# Upstream attribution and local adaptation

Based on [danyuchn/asd-ste100-skill](https://github.com/danyuchn/asd-ste100-skill), version 0.4.0, pinned to commit `d714e5364e16825dbb6fe7194671d6a435e9fb3f`.

Copyright (c) 2026 Dustin Yuchen Teng. The upstream MIT license is retained in `LICENSE` and inside the installable skill directory. Local adaptations and packaging are by Bharath Kumar Ravichandran. No affiliation with or endorsement by the upstream author, Karpathy, ASD, or STEMG is implied.

## Local changes

- Relaxed STE is the default for all text types. Strict mode requires an explicit request.
- Relaxed mode treats the upstream structural rules as guidance, without mandatory length caps or blanket style bans.
- Add a workflow for explaining a new topic, with the answer first, a mechanism, useful examples, and important limits.
- Preserve exact code, commands, identifiers, paths, labels, numbers, units, and safety meaning.
- Keep the linter optional. Its policy is unchanged and is not a relaxed-mode gate or compliance checker.
- Normalize portable skill metadata and add local plugin manifests.

The upstream rule summary, examples, linter, and license are unchanged. Their SHA-256 digests and source paths are recorded in `upstream.json`. `upstream/SKILL.md` preserves the original skill for comparison; the installable `skills/asd-ste100/SKILL.md` is adapted. The upstream examples are illustrative, not universal rewrite recipes or certified STE samples.

## Sources and scope

The relaxed explanation style follows [Karpathy's suggestion](https://x.com/karpathy/status/2105819303471976479), including "80%" STE as a style preference, not a measurable compliance score.

ASD owns the ASD-STE100 standard and trademark. The official standard and dictionary are not bundled and are not covered by this package's MIT license. Obtain the applicable standard from <https://asd-ste100.org/> and observe its distribution conditions. The baseline referenced by the upstream material is Issue 9, January 2025; check the publisher when another or the latest issue is requested.

## Reviewed updates

Do not follow upstream master automatically. Fetch a specific commit, review the diff and executable helper, update the unchanged copies and `upstream.json`, then reapply the documented adaptations to SKILL.md. Verify every recorded digest and run `python3 skills/asd-ste100/scripts/ste-lint.py --selftest` from this package directory. Run workbench render, validation, and isolated install/reinstall/uninstall checks before accepting the update.
