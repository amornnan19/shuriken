# Skills

A skill is a folder with a `SKILL.md` file. The file starts with a name and a description, then holds instructions. Shuriken lists every skill by name and description, and loads the body when you or the model invoke it.

## Where skills are found

| Location | Scope |
|---|---|
| `~/.shuriken/skills/<name>/SKILL.md` | All projects |
| `<project>/.shuriken/skills/<name>/SKILL.md` | One project |

Shuriken no longer reads skills from Claude Code or Codex directories. To bring one over, copy it yourself or use the sync script described below.

## Using them

- Type `/<skill-name>` in the TUI.
- `/skills` lists them.
- The model can list, load, read and reload them through the `skill_manage` tool.

## Examples in this repository

`.shuriken/skills/open-issue/SKILL.md` opens a GitHub issue and renames it to `#N subject`.

## Keeping Claude Code and Shuriken in step

This is outside the program. A user script, `~/.local/bin/shuriken-sync`, copies Claude Code's setup to Shuriken one way and reports drift. A skill folder carrying a `.shuriken-only` marker file is left alone by it. The script is not part of the repository.
