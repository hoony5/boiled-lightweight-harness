# Comparing single and split execution

Protocol only. No model trials or measured results are included.

Freeze the workload, checker, model revision, generation settings, permissions and total token budget before the first run. Keep hidden checks out of worker context. Use the same task and acceptance criteria in both arms.

* **S** submits all modules in one initial request.
* **D+** assigns Core to one worker and API followed by Store to a second worker. Keep the assignment fixed. Integrate outputs in a stable order.

## Contract detail

Cross the five cumulative interface levels with the five cumulative implementation levels. Name each of the 25 cells X{x}-Y{y}. Levels describe disclosed information, not percentages of quality.

| Level | X adds | Y adds |
|---|---|---|
| 20 | Role and observable result | Goal |
| 40 | Ownership and dependencies | Processing phases |
| 60 | Input and output types and field order | Data access strategy |
| 80 | Errors and state invariants | Branch and update order |
| 100 | Public boundary examples | Pseudocode and self-check order |

Keep all business requirements visible. Reject guidance that discloses a hidden interface detail. Freeze one contract per pair and charge its full creation cost to each arm for standalone comparisons. Count that shared expense once in the actual experiment bill.

## Measurement

A suggested design uses five pairs per cell, 125 pairs and 250 arm outcomes. Shuffle cells per repetition and alternate which arm runs first. Avoid sharing caches and worker slots across arms. Reserve the same 32,768 input plus output tokens per arm, including contract generation, reviews, retries and failed attempts. Leave missing usage unknown.

Measure wall time from contract creation through final review, including queueing, integration and rework. Record first-pass and final acceptance separately. Allow up to two repair rounds per arm, retest the full contract and retain every failure. Report missing checks, timeouts and budget exhaustion separately. Compare paired differences and disclose hardware differences. Hardware and assignment changes limit causal claims about parallelism.
