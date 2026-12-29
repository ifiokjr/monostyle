# Skill evals

These evals check how the skill groups related statements into paragraphs and flattens nested decisions.

- `mid-concept-break` — a `group-separation` fix whose blank landed between a buffer and the lines that fill it must be regrouped so each buffer is one paragraph.
- `sub-concepts-in-a-long-run` — a long run with three concepts inside it (timeouts, retries, telemetry) must break at those boundaries, not at the statement limit.
- `build-then-populate` — constructing an object and its immediate setup calls are one paragraph.
- `arrange-act-assert` — a test's phases are the paragraphs; a fixture's preparation lines stay together.
- `long-run-no-boundary` — a twenty-statement run whose seams hide at first glance: the break lands at the concept seams (which are finer than the statement limit suggests), never inside one.
- `reader-load-nesting` — flatten a five-level if/else tree with early returns while preserving the result for each input.
- `skill-examples` — `SKILL.md`'s own Before/After pair keeps showing the mid-concept break and its fix, and the After example is clean under the real binary when it stands alone.

## Running

```console
python3 packages/monostyle__skill/evals/run.py                # self mode
python3 packages/monostyle__skill/evals/run.py --answers DIR  # grade an agent
node --test packages/monostyle__skill/evals/skill-permissions.test.mjs  # Node 24
```

Self mode grades the shipped `expected.*` files and runs in CI. Answer mode grades `DIR/<case>.<ext>` produced by any agent that was given the task files and `SKILL.md` — that is the loop for testing whether the skill's guidance is actually followed, not just whether the reference answers are right.

The Python grader reads answers as text and runs monostyle. Layout cases check paragraph boundaries, reject `group-separation` findings and require every nonblank line to stay unchanged. For `reader-load-nesting`, the grader looks for the function, decision inputs and early returns. It rejects `deep-nesting` findings. These static checks cannot prove that the rewrite preserves behaviour. The grader never executes `--answers` files.

CI also runs the Node test on the checked-in input and reference answer. It compares their results across 32 combinations of role (admin, member, guest or unknown), ownership, suspension and invitation.
