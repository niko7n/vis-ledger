# vis-ledger

## Auto-Tag Idea
This auto-tag pipeline tries to work good on mobile.

### Logic: Confidence Thresholds
- Incremental Learning
- **High Confidence (< 0.15):** Auto-Tag transaction and put it in a "done" bucket
- **Uncertain / Low Confidence (0.15 - 0.40):** Need for human verification, thus put on the "Review Queue"
- **No Match (> 0.40):** Leave tags blank and add it to "Review Queue"

### UI Loop
1. **Summary in the Header:** A bar that shows how many transactions are up for the auto-tag fow
2. **Review Card:** Show a transaction tag card, if the found tags are uncertain or there has been no match

### Implementation
- async loop that manages the state loop (fetching transaction, checking tags, applying, repeat)

