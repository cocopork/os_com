---
name: asterinas-ext4-achillesfs
description: "Develop or validate Asterinas EXT4 and AchillesFS mechanisms using current project authorities and test constraints."
---

# Asterinas EXT4 AchillesFS

Use this skill for the project-specific implementation, validation, or diagnosis
of EXT4, JBD2, PageCache, extent, rNVPC, rNVPCe, rTIO, and their harnesses.

Choose the relevant entry in the [project guide](../../../README.md).
Check implementation claims against the current source and performance claims
against the corresponding experiment. Consult [generic filesystem guidance](../filesystem-development/SKILL.md)
when needed. The following notes describe historical configurations.

- [Architecture](references/architecture.md): ownership and persistent versus
  volatile state.
- [Environment](references/environment.md): build, virtualization, device, and
  harness isolation.
- [Known issues](references/known-issues.md): evidence-backed failure patterns
  and validation boundaries.

Record the source revision and dirty state before running validation. Preserve
unrelated working-tree changes and treat incomplete or missing completion
evidence as non-results.
