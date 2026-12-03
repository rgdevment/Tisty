# When what you write down is code

This is a page of the guide.
It's for what pages do best: keeping the fix you found at eleven at night.
Six months from now you won't remember it.

A code block takes the colours of its language.
`title=` gives it the file's name.
To add one, type `/` and pick **Code block**.

```rust title="src/walk.rs"
fn time_to_take_her_out(hour: u8, been_out: bool) -> bool {
    match (hour, been_out) {
        (7..=9, false) => true,
        (20..=22, false) => true,
        _ => false,
    }
}
```

That's Rust, the language Tisty is made in.
Here is the same thing told as a flow. Sometimes it's quicker to understand:

```mermaid
flowchart TD
  A[Rina stares at you] --> B{Been out today?}
  B -- No --> C[Take her out]
  B -- Yes --> D{Still looking at you?}
  D -- Yes --> C
  D -- No --> E[It was hunger]
  C --> F[Comes back muddy]
  F --> A
```

A program's settings, in JSON, in colour:

```json title="settings.json"
{
  "language": "en",
  "walks": ["08:00", "21:00"],
  "remind": true,
  "vet": { "name": "South Clinic", "phone": "+56 9 1234 5678" }
}
```

A query you wrote once and that worked:

```sql title="spending.sql"
SELECT month, SUM(amount) AS total
FROM spending
WHERE category = 'vet'
GROUP BY month
ORDER BY total DESC;
```

The command you can never remember:

```bash title="photos.sh"
rsync -a ~/Photos/Rina/ /Volumes/Backup/Rina/
```

And what changed between the version that worked and the one that did not:

```diff
- const WALKS: u8 = 1;
+ const WALKS: u8 = 2;
```

> [!TIP]
> The file's name shows in the block's header, and in the PDF too. Print this page and the colours come with it.

When code sits inside a sentence, it goes between backticks: `cargo build --release`, `Ctrl` + `C`, `~/Photos/Rina`.
That's inline code. It has no colours because it doesn't need them.

One last tip, worth more than the code itself: write underneath **why** it was like that.
The block tells you what you did.
The line after it tells you why, and that's the part you forget.
