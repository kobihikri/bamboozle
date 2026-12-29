---
name: deep-review
description: Explicit deep independent review.
context: fork
agent: deep-reasoner
background: false
---
<!-- background stated explicitly: the caller waits for this verdict in the
turn; a silent default would let the result arrive nobody-knows-when. -->
Review $ARGUMENTS from the smallest sufficient evidence packet. Return findings, evidence, uncertainty, and smallest corrective action.
