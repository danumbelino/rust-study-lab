# Git Workflow Checklist for Rust Study Lab

This document is a practical guide for managing changes in the `rust-study-lab` repository.

It is written as a reference for my study workflow, so I can repeat the same process with each activity and later review the steps when needed.

---

## 1. Start from a clean base

Before working on a new activity, I make sure my local repository is synchronized with GitHub.

```bash
git branch --show-current //list current
git branch //list local
git branch -r //list remote
cd ~/Documentos/rust-study-lab
git switch main
git pull origin main

#Create a new local projetc

mkdir my-project && cd my-project

#start a local repo

git init

# Create a README.md

echo "# Meu Projeto" > README.md

git add README.md

git commit -m "first commit"

#Create a remote repo

# public

gh repo create my-project --public --source=. --remote=origin --push

# Or private

gh repo create my-project --private --source=. --remote=origin --push

```

### Why this matters

- `git switch main` puts me on the stable branch.
- `git pull origin main` brings the latest remote changes to my machine.
- This avoids starting from an outdated version of the project.

---

## 2. Create a branch for the activity

For Activity 01, I use a dedicated branch:

```bash
git switch -c feature/activity-01
```

### Why this matters

- The branch keeps the work isolated.
- It prevents unfinished changes from going directly into `main`.
- It makes the history easier to understand later.

### Branch naming pattern

- `feature/activity-01`
- `feature/activity-02`
- `feature/activity-03`

---

## 3. Move to the activity folder

For Activity 01, the exercise lives here:

```bash
cd activities/01-variable-and-types
```

If the Rust project is inside a Cargo folder, I enter that folder too:

```bash
cd variable_and_types
```

### Why this matters

- It helps me know exactly where the code belongs.
- It keeps each exercise organized in its own place.

---

## 4. Edit the files

In Activity 01, I may change files such as:

- `README.md` at the repository root.
- `activities/README.md`.
- `activities/01-variable-and-types/README.md`.
- `activities/learning-log.md`.
- `activities/01-variable-and-types/variable_and_types/src/main.rs`.

### Why this matters

- Documentation explains the purpose of the repository.
- Code changes show the practical exercise.
- Notes help me remember what I learned.

---

## 5. Check the current status

Before staging changes, I inspect what Git sees:

```bash
git status
```

### Why this matters

- It shows which files were modified.
- It helps me confirm that only the expected files changed.
- It prevents accidental commits.

---

## 6. Review the differences

If I want to inspect the content of the changes, I use:

```bash
git diff
```

### Why this matters

- It shows the exact lines that changed.
- It helps me catch mistakes before committing.
- It gives me a quick review of the work.

---

## 7. Stage the changes

When the changes are ready, I add them to the staging area:

```bash
git add .
```

### Why this matters

- `git add .` prepares the changes for the next commit.
- It collects the files from the current directory downward.
- I usually run it from the repository root to avoid confusion.

If I want to add only one file:

```bash
git add activities/01-variable-and-types/README.md
```

---

## 8. Commit the work

For the Activity 01 exercise, I use a clear commit message:

```bash
git commit -m "feat: add variables and types exercise"
```

If I also changed documentation:

```bash
git commit -m "docs: add activity 01 README"
```

If I improved the logic:

```bash
git commit -m "refactor: improve age calculation logic"
```

### Why this matters

- A commit is a saved checkpoint in the project history.
- Small commits are easier to read and review.
- Clear messages explain the intention of the change.

---

## 9. Push the branch to GitHub

To upload the branch and make it available remotely:

```bash
git push -u origin feature/activity-01
```

After the first push, later updates can usually be sent with:

```bash
git push
```

### Why this matters

- GitHub now has the branch.
- I can open a pull request from it.
- My work is backed up remotely.

---

## 10. Open the Pull Request

On GitHub, I create a Pull Request:

- Base branch: `main`
- Compare branch: `feature/activity-01`

### Suggested title

```text
Activity 01: Variables and Types
```

### Suggested description

```md
This pull request adds the first Rust study activity focused on variables, types, and conditional logic.

The activity includes:
- a small Rust example,
- activity-specific documentation,
- and study notes in English.

This repository is being used as a personal study lab to simulate a professional workflow.
```

### Why this matters

- The PR explains the purpose of the work.
- It gives review context.
- It makes the repository look like a real team project.

---

## 11. Review the Pull Request

Before merging, I check:

- the branch base is correct.
- the compare branch is correct.
- the title is clear.
- the description explains the change.
- the modified files are expected.
- no temporary files were committed.
- `target/` was not added by mistake.

### Why this matters

- The PR is the final review gate before merge.
- It helps me think like a reviewer.
- It keeps the repository professional.

---

## 12. Merge the Pull Request

If everything looks good, I merge it on GitHub.

After that, I can delete the branch if it is no longer needed.

### Cleanup commands after merge

```bash
git switch main
git pull origin main
git branch -d feature/activity-01
git push origin --delete feature/activity-01
```

### Why this matters

- `main` stays updated.
- The feature branch is no longer needed.
- The repository remains clean.

---

## 13. Keep a learning log

I use notes to record what I learned during the activity.

Example:

```md
## Activity 01 Notes

- I practiced variable declarations.
- I used primitive types.
- I worked with basic conditional logic.
- I learned how to structure a Rust project inside a study repository.
- I used a branch-based workflow from start to finish.
```

### Why this matters

- It helps me remember the learning process.
- It creates material for future review.
- It improves my technical writing in English.

---

## 14. Repeat the same flow for future activities

The same pattern can be reused for Activity 02 and Activity 03:

```bash
git switch main
git pull origin main
git switch -c feature/activity-02
# work on the activity
git add .
git commit -m "feat: add loops exercise"
git push -u origin feature/activity-02
```

```bash
git switch main
git pull origin main
git switch -c feature/activity-03
# work on the activity
git add .
git commit -m "feat: add conditionals exercise"
git push -u origin feature/activity-03
```

### Why this matters

- Repetition builds confidence.
- The workflow becomes automatic.
- The repository grows in an organized way.

---

## Quick memory version

When I forget the process, I can remember this sequence:

1. update `main`.
2. create branch.
3. edit files.
4. check status.
5. review diff.
6. stage changes.
7. commit.
8. push.
9. open PR.
10. review.
11. merge.
12. clean up.

---

## Final reminder

This workflow is intentionally simple.

The purpose is not only to store code, but also to practice:

- Rust fundamentals,
- branch discipline,
- clear commits,
- and English-first documentation.

That is the standard I want to keep for this study lab.
