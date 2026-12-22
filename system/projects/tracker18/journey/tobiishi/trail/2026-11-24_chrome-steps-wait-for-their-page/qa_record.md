# QA record — 2026-11-24_chrome-steps-wait-for-their-page

Change: 2026-11-24_chrome-steps-wait-for-their-page

Way in: browser

Base commit: 991d23d77a83e48dc2a4d6f1c7468dbd75492ec2

No reach: The browser way in opens the tracker's pages in headless Chromium through Playwright, from a tracker the scenarios start, so it reaches only what the tracker serves; every behaviour this change adds, changes or keeps belongs to the end-to-end test harness under tests/e2e/ and its unit and architecture tests (how click_to_load and press_to_load wait for the answer page, their bound and failure words, the press, the adapters, the collection, the release lines and start press, the walks, the three runs of the layer and the cause recorded in the change folder), none of which any page shows, and CP-863 keeps the tracker's own code, the one thing the way in reaches, unchanged; the NFDR's § 9 says the same of layer 7, that a Behave pass says nothing about the end-to-end browser bar, which only layer 5 holds.

Review notes: The sort, by the spec's rule labels — new or changed: CP-851, CP-852, CP-855, CP-857, CP-858, CP-859, CP-860, CP-861, CP-870; kept: CP-853, CP-854, CP-856, CP-862, CP-864, CP-865, CP-866, CP-867, CP-868, CP-869, CP-871; untouched: CP-863. CP-855 is sorted new or changed because its first part, CP-851 to CP-854 holding in each leg, is new, while its second part, one sequence of port calls above the port, is kept; it is one rule, so it takes the kind of the part the change moves. CP-857 to CP-859 state evidence and records the change adds, not a behaviour of the running product, and are sorted new or changed for that reason. CP-871 is sorted kept because the request says bar 5 holds with the change, not that it moves. No rule needed rewording to be shown, and no question is raised for the Product Owner.
