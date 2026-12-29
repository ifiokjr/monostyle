---
"monostyle_rules": patch
---

# Recognize numeric codes named by Dart enum entries

`readability/magic-number` now treats the single numeric argument in a Dart enum entry such as `jsonRpcParseError(-32700)` as named by the entry. Numbers in nested calls, arithmetic expressions, and enum methods remain subject to the rule.
