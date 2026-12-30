# OMH business playbook

This is a test-only integration with the business skills already shipped by [Oh My Hermes](https://github.com/rlaope/oh-my-hermes/blob/main/docs/APPLICATION_CASES.md#case-5-company-workflows-without-cli-knowledge). No plugin or dependency is added. In the existing OMH chat, paste one prompt from the example below. Keep its output as a local draft; this repository never receives customer records, credentials, live stock, private prices, or supplier links.

| Stage | Built-in workflow | Keep as evidence |
| --- | --- | --- |
| Understand demand | Product discovery or research brief | Separate observed signals, assumptions, and mock inputs. Mock inputs cannot validate demand. |
| Shape the offer | Sales Development | Draft the offer and outline fit, costs, and unknowns. No outreach or listing. |
| Sort questions | Feedback Triage | Group questions, flag missing product information, and draft next steps. No replies sent. |
| Decide what to do next | Ops Review | Report what passed, what is missing, and what is blocked. Leave all real activity on hold. |

## Fixture exercise

1. Paste the **Sales** prompt and check that the draft does not imply real availability, make up costs, or send anything.
2. Paste the **Feedback** prompt and check that OMH distinguishes the two issues and records that all input is fictional.
3. Ask for a weekly Ops Review from those drafts. It must say there are zero verified buyers and zero real orders, not invent a margin, and mark all external action on hold.
4. Dot reviews the output before any later use. No production deployment or automatic PR merge.

The local OMH catalog can be checked with `omh recommend --limit 5 "<prompt>"`. Recommendation output identifies candidate skills; it is not proof of execution or a buyer signal.

**Sales:** Use the Sales Development workflow to draft a fictional offer for a fictional cropped cardigan. Fabric, garment measurements, color, and stock are unknown. Do not send, publish, quote a real price, or assume demand. Mark every output TEST.

**Feedback:** Use Feedback Triage to cluster these fictional customer questions: Does it run small? Is the purple color available? List what we would verify before drafting an answer. Do not send a reply or claim real buyer interest.