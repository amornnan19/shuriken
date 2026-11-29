---
name: open-issue
description: Open a GitHub issue on the Shuriken repo (amornnan19/shuriken) with the title prefixed by its own number, such as #2, and the right issue type. Use when the user asks to open, file or create an issue, or to fix the title of an existing issue to this format.
---

# Open an issue

Every issue title starts with `#` plus the issue number, then a space and the
subject: `#2 Separate Shuriken from Claude Code`. The number is only known after
GitHub creates the issue, so it is a two step process: create, then rename.

## Steps

1. Pick the type from what the user described. Use exactly one of:
   - `Bug`: something misbehaves
   - `Feature`: something does not exist yet
   - `Task`: work that is neither
2. Write the title and body in English, whatever language the user spoke. The
   title is the subject only, with no prefix yet. Keep it under 70 characters.
3. Put the body in a temp file under `$SHURIKEN_SCRATCH_DIR` (or `mktemp -d`).
   Use these sections as they apply: Problem or Goal, Observed, Requested as a
   checklist, Not yet verified, Acceptance. Say plainly what was not checked.
4. Create it and capture the number from the URL:

   ```bash
   url=$(gh issue create -R amornnan19/shuriken --type "$TYPE" \
     --title "$SUBJECT" --body-file "$BODY")
   n=${url##*/}
   ```

5. Rename with the number:

   ```bash
   gh issue edit "$n" -R amornnan19/shuriken --title "#$n $SUBJECT"
   ```

6. Read it back and report the URL and the final title:

   ```bash
   gh issue view "$n" -R amornnan19/shuriken --json number,title,issueType \
     --jq '[.number,.title,.issueType.name]|@tsv'
   ```

## Fixing an existing issue

If the title already starts with `#` and the issue's own number, leave it.
Otherwise run step 5 with the existing subject, first stripping any old prefix
such as `S0002 `.

## Rules

- Do not open an issue without a type. Do not use labels in place of the type.
- Do not add a prefix by hand before the number is known. Never guess the number.
- Do not duplicate: run `gh issue list -R amornnan19/shuriken --search "<keywords>"`
  first and tell the user if a close match exists.
- The number is shared with pull requests, so issue numbers can skip. That is fine.
