---
name: asd-ste100
description: Explain clearly with relaxed Simplified Technical English.
version: 0.4.0
author: Dustin Yuchen Teng; adapted by Bharath Kumar Ravichandran
license: MIT
platforms: [linux, macos, windows]
metadata:
  hermes:
    tags: [explanations, writing, simplified-english, clarity]
    related_skills: []
  upstream:
    author: Dustin Yuchen Teng
    repository: https://github.com/danyuchn/asd-ste100-skill
    revision: d714e5364e16825dbb6fe7194671d6a435e9fb3f
  adaptation:
    author: Bharath Kumar Ravichandran
---

# Simplified Technical English (ASD-STE100)

ASD-STE100 is a controlled-language standard built by the aerospace and defense industry (ASD, the AeroSpace and Defense Industries Association of Europe) to stop maintenance technicians from misreading English instructions. The standard removes the two biggest sources of misreading: words with more than one meaning, and sentences with more than one possible structure.

This skill borrows that same discipline for a different reader: an **AI agent or a downstream system** that has to parse an English string — an error message, a tool description, an inter-agent instruction, a status report — without a human in the loop to resolve ambiguity. If a maintenance technician can misread "close the valve" as an adjective ("the valve that is near") instead of a command, so can a language model.

## When to Use This Skill

- An agent's output (explanation, instruction, log message, tool description) reads as dense, jargon-heavy, or ambiguous.
- Text will be consumed by another agent, a translation pipeline, or a non-native English reader, and misparsing has a real cost.
- You are writing a prompt, system message, or tool description and want to remove ambiguity before a model ever sees it.
- You want a **before/after** comparison showing exactly which rule was violated and how the rewrite fixes it. Ask for it — the default output is the rewritten text alone (see Output Format).

This skill is not for creative or marketing copy — STE is deliberately flat and literal. Do not apply it to text where voice, nuance, or persuasion is the point.

## Two Modes

Default to **Relaxed STE**, including for procedures and tool descriptions. Use **Strict** only when the user explicitly requests it. Keep the choice internal unless asked. Apply this skill to the requested output, not all future replies or unrelated files.

**Relaxed STE (default; "80% STE").** Aim for natural, direct explanations. Prefer short sentences, active voice, common words, explicit conditions, and consistent technical terms. Treat the structural tables and scan checklist below as editing guidance, not hard requirements. Do not enforce fixed word limits or blanket bans on semicolons, phrasal verbs, nominalization, or compound tenses. Keep useful complexity when it preserves precision or reads more naturally. "80%" is a style preference, not a compliance score. No dictionary lookup or compliance disclaimer is required for ordinary explanations.

**Strict (explicit request only).** Apply the structural rules below, subject to meaning preservation. Check exact vocabulary against the applicable official dictionary when available. Without it, describe the result as a strict-style attempt, not verified compliance. The baseline is Issue 9 (January 2025); use another issue when requested. Verify rule citations against the applicable issue before reporting confirmed violations.

## Explain a new topic

When the user asks a question rather than supplying text to rewrite:

1. Identify what the reader needs to understand and infer their knowledge from context. Do not require source text or unnecessary setup questions.
2. Lead with the central answer. Explain the mechanism next, then important limits and trade-offs.
3. Define necessary technical terms at first use and keep the names consistent. Do not force a precise topic into an artificially small vocabulary.
4. Use a small concrete example when helpful. Make causal relationships and conditions explicit. Preserve the depth required by the question; simple language must not become shallow reasoning.
5. Distinguish established facts, uncertainty, and assumptions. Do not invent engineering details to make an explanation smoother.
6. Read for understanding. Remove repetition, but join choppy fragments when a natural sentence is clearer. Return the explanation directly, without a mode badge or process report.

For rewrites, preserve all code blocks, inline code, commands, identifiers, paths, UI labels, values, and units exactly. Simplify surrounding prose instead. Preserve warning severity, negation, conditions, and sequence. Do not weaken a requirement into advice. If a source is ambiguous, flag the ambiguity instead of inventing an interpretation.

## Source and Scope

This skill encodes the **rule categories** of ASD-STE100 Issue 9 (Jan 2025): 53 writing rules across 9 sections covering word choice, grammar, sentence structure, and style, backed by a dictionary of ~900 approved words (one meaning, one part of speech each) and ~1,200 words to avoid with suggested replacements. See `references/writing-rules.md` for the full rule summary and citations.

It does **not** reproduce ASD's ~900-word approved dictionary verbatim. ASD-STE100 is free to obtain, but it is not free to redistribute: Issue 9, page 2 states that "no reproduction or publication of it, in whole or in part, shall be made without the written authority of an officer of ASD," and grants free reproduction rights only to eight listed categories (ASD/AIA/AIAC member associations and their member companies and customers, member-state defence ministries, A4A, airworthiness authorities, and universities and research institutes for educational purposes). This project is in none of them, so the dictionary stays out of this repo.

Instead, this skill applies the *underlying principle* (pick the plainest, most common word available and use it the same way every time) rather than checking against a fixed word list. When exact ASD-approved wording matters (e.g. actual aircraft maintenance documentation), get the standard and check word-by-word against the real dictionary. Request it from the [official downloads page](https://www.asd-ste100.org/STE_downloads.html) — note that this is a request form that emails you a link, not a direct download.

## Core Rewrite Rules (strict rules; relaxed guidance)

STE's rules divide into two kinds, and this skill can only fully deliver one of them. **Structural rules** are self-contained: they describe sentence shape, and you can apply them from the description alone. **Lexical rules** are defined entirely by the official ~900-word dictionary, which this skill deliberately does not reproduce (see Source and Scope). Without that dictionary, the lexical rules degrade from a checkable standard into a preference for plain words.

Use these tables according to the selected mode. In relaxed mode they are suggestions, not compliance gates. In strict mode report material verification limits rather than implying dictionary compliance you cannot verify.

### Structural rules — apply these

| Rule | Do | Don't |
|---|---|---|
| Active voice | "The agent deletes the file." | "The file is deleted (by the agent)." — unless the actor is genuinely unknown or irrelevant |
| No phrasal verbs (Rule 9.3) | "Remove the panel." / "Start the job." | "Take off the panel." / "Spin up the job." — a two-word verb has meanings the parts do not predict |
| One instruction per sentence | "Open the file. Read line 3." | "Open the file and read line 3, then check if it matches." |
| Sentence length | ≤20 words for instructions/procedures, ≤25 words for descriptions | Long compound/subordinate-clause sentences |
| No semicolons (Rule 8.1) | Split into separate sentences | Any semicolon at all — STE bans the mark outright, not only as a clause join. (Rule 8.1 permits every other standard punctuation mark. The em dash is *not* banned by STE, though it often signals a sentence that should be split.) |
| Noun clusters | ≤3 words stacked as a noun phrase ("fuel pump valve") | 4+ word noun stacks ("high pressure fuel pump inlet valve assembly") |
| No ellipsis | Keep the subject, verb, and article explicit even if it reads longer | Drop words to save space ("Files not backed up will be lost" → ambiguous which files) |
| Keep modality | "The request **may have** failed." stays "may have" | Promote a hedge to a fact ("The request failed.") or invent a certainty the source did not state |
| Paragraph limits | One topic per paragraph, ≤6 sentences | Multi-topic paragraphs |
| Lists for sequences | Use a numbered or bulleted list for 3+ steps or conditions | Bury a sequence inside one prose sentence |

### Lexical rules — direction of travel only

| Rule | Do | Don't | Why it is weaker here |
|---|---|---|---|
| One word, one meaning | Pick one verb for one action and reuse it every time (e.g. always "check", never mix "check"/"verify"/"confirm" for the same action) | Rotate synonyms for the same idea across a document | Consistency within a document is checkable. Which word is the *approved* one is not, without the dictionary. |
| One part of speech per word | "Apply oil to the valve" (oil = noun) | "Oil the valve" (oil = verb) | Whether "oil" is approved as a noun only is a dictionary fact. Prefer the noun form when both read equally well. Do not claim compliance. |
| Verb, not noun (Rule 3.7) | "Analyze the log." | "Perform an analysis of the log." — a noun form of an action makes the sentence longer and hides who acts | Rule 3.7 says "use an **approved** verb to describe an action." Preferring the verb form is safe to apply anywhere. Knowing which verb is the approved one needs the dictionary. |
| Domain terms | Keep necessary technical nouns/verbs, but define them once if not common English (STE allows a project-specific glossary beyond its base dictionary) | Use jargon without ever defining it | The glossary allowance is real STE, but the base dictionary it extends is absent. |

### Simple tenses — apply with one exception

STE permits infinitive, imperative, simple present, simple past, simple future, and past participle as adjective. It excludes present perfect and other compound forms: "we received the report", not "we have received the report".

Aircraft manuals never need present perfect, so the exclusion costs the standard nothing. Other text is not always so lucky. "The job has completed" (and its output is available now) and "the job completed" (at some past point) are different statements, and status text frequently needs the first. **In strict mode, where the compound form carries information the simple form cannot — current relevance, or a hedge as in "may have failed" — keep it and flag the departure.** Elsewhere in strict mode, follow the rule. In relaxed mode, tense changes are optional clarity edits: retain natural compound forms without flagging a departure or adding compliance commentary.

## Scan Checklist

These six habits cover most of what makes machine-written English hard to parse. Use this checklist to find candidates, not proof of ambiguity. Context and meaning determine whether an edit helps.

1. **Synonym rotation** — the same thing gets several names in one document ("the user", "the customer", "the client"). The reader cannot tell whether they are one thing or three. Fix: pick one name, use it every time.
2. **Hedge stacking** — helper verbs and qualifiers pile up until the sentence asserts nothing ("it is important to note that this may potentially help to improve"). Fix: remove redundant framing while preserving every meaningful uncertainty qualifier. Never delete a claim merely because it is uncertain.
3. **Nominalization** — an action frozen into a noun ("perform an analysis of", "provides assistance to"). Fix: use the verb ("analyze", "helps").
4. **Marketing adjectives** — words that claim quality instead of showing it: seamless, robust, powerful, cutting-edge, effortless, blazing-fast. Fix: delete, or replace with the measurement that earns the claim.
5. **Run-on sentences** — several ideas joined by semicolons or em dashes. Fix: one idea per sentence.
6. **Soft phrasal verbs** — spin up, reach out, dive into, kick off. Fix: use the single plain verb (start, contact, read, begin).

## Process

1. Pick the mode (Relaxed by default; Strict only on explicit request). Say which only when the user asked for the rule table — see Output Format.
2. Read the input text once for meaning — do not start rewriting before you understand what it must still say afterward.
3. Walk the input sentence by sentence. In relaxed mode, edit only where the rules improve understanding; do not treat deliberate stylistic exceptions as violations. In strict mode, check the structural rules and distinguish verified deviations from suggestions. The optional linter has no relaxed mode and cannot establish compliance. See Optional linter below.
4. Rewrite each flagged sentence to fix the violation while preserving the original meaning exactly. If a rewrite would drop necessary precision (a safety condition, a scope qualifier, a number), keep the longer phrasing and flag it instead of silently simplifying.
   - **Check modality before you commit to a rewrite.** Hedges ("may", "could", "sometimes", "is likely to") carry the author's confidence, and confidence is content. A shorter sentence that upgrades a hedge to a fact is not a simplification — it is a different claim. This is the most common way a well-intentioned STE rewrite goes wrong, because hedges are exactly what a length cap tempts you to cut.
   - Never add a fact the source did not state. A rewrite that reads better because it supplies a cause, a frequency, or a mechanism has stopped being a rewrite.
5. Output the rewritten text (see Output Format). Keep the mode choice and the rule analysis internal unless the user asked to see them.
6. If the input needs no edits, return it unchanged for a rewrite request. For a review request, say that no changes are needed without claiming certification.

## Output Format

**Default: the explanation or rewritten text, and nothing else.** Most callers want a result they can paste straight into a tool description, an error string, or a prompt. Print the simplified text on its own. Do not add a preamble about this skill, a mode announcement, a violation count, a summary of what changed, a rule table, or a closing offer to explain further.

For a strict rewrite only: if step 4 kept a longer phrasing on purpose, add a single line after the text, prefixed `Kept as-is:`, naming the phrase and the precision that would have been lost. Omit the line when there is nothing to report.

**On request: the rule table.** When the user asks to see the reasoning — "show the diff", "which rules did it break", "explain the changes", "before/after" — output this table instead. Keep the selected mode; asking for reasoning does not request strict STE. In relaxed mode, report clarity suggestions, not compliance violations. The rows below illustrate strict-mode edits, not required relaxed-mode changes:

```markdown
| Rule or clarity suggestion | Original | Simplified |
|---|---|---|
| Present perfect tense | "We have received your request." | "We received your request." |
| Noun cluster (4+ words) | "the agent task queue priority handler" | "the handler that sets task-queue priority" |

Mode: <selected mode: Relaxed or Strict>. State only the findings actually checked; do not copy example totals.
```

Follow the table with a one-line note on anything you deliberately did **not** simplify, and why (usually: simplifying would lose required precision).

## Boundaries

**Will:**
- Rewrite ambiguous or dense English into short, single-meaning, active-voice sentences.
- Return the rewritten text alone by default, and name the rules it applied when the user asks.
- Preserve every fact, condition, and scope qualifier in the original.
- Preserve the strength of every hedge, and add no claim the source did not make.
- Suggest a one-line glossary entry for domain terms that must stay.

**Will not:**
- Reproduce ASD's official ~900-word dictionary as if it were memorized verbatim — always treat the official download as the source of truth for exact approved wording.
- Simplify creative, marketing, or persuasive copy where voice and nuance are the point.
- Silently drop a safety condition, exception, or scope qualifier to shorten a sentence — it will flag the trade-off instead.
- Convert "may have failed" into "failed", or "could be caused by X" into "X is the cause" — losing a hedge changes the claim.
- Guarantee an aerospace/defense-grade STE-compliant document. This is a general-purpose clarity tool inspired by STE, not a certified STE authoring tool.
- Make weak content true or useful. STE fixes the *form* of a text, not its substance. A hollow paragraph rewritten under these rules becomes a clean, short, well-punctuated hollow paragraph. If the text has nothing to say, no rewrite fixes that — say so instead of polishing it.
- Shorten past the point of clarity. Cutting words is not the goal. Removing ambiguity is the goal. Past a certain point compression starts costing the reader time rather than saving it, so stop when the sentence is unambiguous, not when it is shortest.

## Optional linter

Use `terminal` (or the host's command tool) to run the bundled helper, with paths resolved relative to this skill directory:

```text
python3 scripts/ste-lint.py --selftest
python3 scripts/ste-lint.py --json path/to/document.md
python3 scripts/ste-lint.py --baseline 5 path/to/document.md
python3 scripts/ste-lint.py --disable synonym-rotation path/to/document.md
```

Python 3 is required only for this optional helper. The writing workflow itself needs no executable dependency. The helper is unchanged upstream code: regex heuristics, not a grammar or dictionary checker. It uses a general 25-word threshold and does not identify every 20-word procedural limit. Its "hard" findings reflect its own policy, not a relaxed-mode acceptance test. Review findings manually; never change code tokens, remove uncertainty, or flatten distinct concepts to satisfy it.

## Verification

- The explanation answers the question and preserves the required depth.
- Rewrites preserve facts, exact tokens, uncertainty, conditions, and safety meaning.
- Relaxed mode reads naturally without hard-rule enforcement or compliance chatter.
- Strict mode is explicit and reports only checks actually performed.
- The reference summary and examples are upstream aids, not the official standard or universal rewrite recipes. Do not imitate an example that adds content or strengthens a requirement.

## Additional Resources

- **`references/writing-rules.md`** — fuller summary of the 9 rule sections and dictionary structure, with citations to the official standard and secondary sources.
- **`examples/before-after.md`** — worked examples: rule illustrations, and agent-output examples built for this skill.
- **`scripts/ste-lint.py`** — deterministic, stdlib-only linter for the structural rules, including dangling-conjunction in supported list items, plus a synonym-rotation check (one word, one meaning) scoped per file. Exit 1 when hard violations exceed `--baseline` (default 0); advisory findings (passive voice, compound tenses) never fail the run; `--disable` silences named rules. It never flags hedges or modality: those are content, not style, and `--selftest` asserts that "may have failed" passes clean.
