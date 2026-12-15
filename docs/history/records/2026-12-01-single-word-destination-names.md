---
id: 2026-12-01-single-word-destination-names
title: Destinations and sections take one name, not "A & B" pairs
date: 2026-12-01
kind: decision
summary: Paired navigation names such as "Tasks & Projects" and "Permissions & Context" become single names chosen from what each page actually holds; ids stay the same.
tags: [ui, copy, navigation, design]
decided-by: owner
owner-words: "Replace the component titles and sidebar that are like "A & B" with appropriately named single titles" (2026-11-30)
---

# Destinations and sections take one name, not "A & B" pairs

## Context
Eleven sidebar entries and page titles named two things ("Tasks & Projects", "Data & Backups").
In most of them the second half is a field, a subsection or a single setting of the first, so the
pair overstated the page and made the sidebar long and uneven.

## Decision
The owner approved these names; ids, links and saved view state are unchanged.
- Main workspace: P05 Tasks (projects are a task field and filter), P06 Habits (there is no
  separate routine concept), P07 Reflection (it holds the Journal, Wellbeing and What helped tabs,
  so naming it after one tab would repeat that tab), P08 Goals (aspirations are a section of it),
  P09 Reviews (a period look-back; matches `ReviewsPage`).
- Configuration: C03 Personality, C06 Notifications, C07 Shortcuts (the wheel is the shortcut
  wheel), C09 Modules, C10 Permissions (activity context is an opt-in permission), C11 Data (also
  holds the data profile and restore, so "Backups" would be too narrow).
- Text that names a page (notices, tooltips, core messages) uses the new names. Archived plans keep
  the old names as historical records.

## Alternatives considered
- "Wellbeing" or "Journal" for P07: each is already a tab name on that page.
- "Backups" for C11: leaves out the data profile and location.
