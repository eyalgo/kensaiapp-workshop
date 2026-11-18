# QA record — 2026-11-18_carry-tracker17-code

Change: 2026-11-18_carry-tracker17-code

Way in: browser

Base commit: c6e10b306990789b23e2421f7d077d4b449ec2d9

Red commit: a230509f9cdcdc8199babb2a84bb903d1eab2659

Scenario: features/the_carried_tracker_keeps_its_rules.feature:7 — new or changed — CP-2 — failed

Scenario: features/the_pages_keep_their_stylesheet.feature:6 — new or changed — CP-3 — failed

Scenario: features/the_pages_name_tracker18.feature:7 — new or changed — CP-6 — failed

Scenario: features/the_pages_name_tracker18.feature:21 — new or changed — CP-6 — failed

Scenario: features/the_pages_name_tracker18.feature:28 — new or changed — CP-6 — failed

Scenario: features/the_tracker_serves_on_its_own_address.feature:7 — new or changed — CP-4 — failed

Review notes: (1) No kept scenario: at the base, `python3 main.py` exits at once and writes nothing, so nothing the tracker shows in a browser exists in tracker18 before this change, and every behaviour the browser reaches is new. The starter's three sample scenarios test nothing of the product and are left as they are (CP-19). (2) Sort: CP-2, CP-3, CP-4, CP-5, CP-6 and CP-18 are new or changed. CP-1 and CP-7 to CP-31 are sorted untouched: each states the product's source files, tests, docstrings, manifest, README or gates, not a behaviour a person or program sees from the running tracker, and their checks are the carried tests' and the gates'. CP-20 is met by this step's own feature files. (3) Not reached through the browser: CP-4's start line, CP-5's refusal on standard error and its exit status, and CP-18's timed run are a program's output and exit status, which the browser way in does not read. No scenario shows them, and the carried start and timed-run tests hold them. CP-4's scenario shows the serving half instead: the Projects page at http://127.0.0.1:8018. (4) Added for CP-2: CP-2 states syntax-tree identity, which no scenario can show from outside, so its scenario shows a sample of the behaviour that identity keeps. A project and a task made on the pages are saved, the new task's status is "todo", and both are still there after a Ctrl-C and a second start from the same folder. (5) CP-3's byte identity cannot be seen in a browser, so its scenario shows that the page is drawn with the stylesheet the tracker serves at /style.css, with rules in it. (6) CP-6's "every page" is shown on seven pages (Projects, a project's Tasks and Summary, All tasks, a task, People, Not found). The page a start on unreadable saved data serves gets a scenario of its own, and the spec's tracker17-named project example gets one too. (7) Each scenario starts the tracker as `python3 main.py` from a fresh copy of the product folder that holds no saved data, and leaves out data/, .behave/, tests/ and docs/. So a run never reads or writes the operator's saved data, and each scenario starts empty. The address is fixed at 8018, so a scenario fails when something else holds 127.0.0.1:8018, the condition CP-28 states for the suite. (8) The starter's `page_heading` returns only a page's first heading, and these scenarios need the title, the header and the forms. So they open headless Chromium through Playwright in a helper of their own, `.behave/features/tracker_browser.py`, which reuses the starter's messages for a missing browser, and no starter file is edited (CP-19). The new modules hold none of CP-16's forms, pass Ruff 0.16.10's format and check at line length 100 and py311 (CP-30), and cite only this spec's CP-2, CP-3, CP-4 and CP-6 and paths that exist (CP-8 to CP-10). (9) Steps find controls by visible label, role, text and title, never by an id or a class. A task's list row is matched by its visible title, because its link is named "Buy flour, number 1 on the task list". (10) Checked before the verdict on a scratch product built as the spec describes: tracker17's carried parts, with port 8018 and the eleven name strings changed. All nine scenarios passed, the starter's three included. Each of three breakages failed the scenarios that show what it broke. Names left as tracker17 failed the three CP-6 scenarios. Without the stylesheet, CP-3's failed. On port 8017, all six failed.
