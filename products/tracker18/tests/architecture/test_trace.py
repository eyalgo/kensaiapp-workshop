"""The pointer test: every pointer a docstring or a comment holds points at tracker18's own records
(SDD § 4 TS-3 and TS-4).

Checks SRS NFR-9 (a reader can reach the code that builds a feature from the requirement) and
acceptance criterion AC-5 (the trace). NFDR QC-11 is the clause. The table under SDD § 4 TS-3 is
read from docs/SDD.md each time the suite runs, by its `Entry point` column. A row is landed when
the file it names exists, and the rows listed in LANDED_ENTRY_POINTS are the ones that must be. The
check runs both ways, so a landed row that is not listed fails as a listed row that is not there
does. Each landed entry's docstring names a requirement, an application module, a web module and a
test module. Every test module's docstring names a requirement or an acceptance criterion the SRS
accepts. The sweep reads every docstring and every comment of every Python file under the product
root, and fails on a path that does not exist, a path inside tracker17's copy, an identifier that
tracker18's records do not state, a change-unit form that belongs to one of tracker17's change
units, and a decision pointer written in the wrong form. Whether an identifier means there what the
pointer means is held by review at code integrity, and no test here decides it.
"""

from __future__ import annotations

import ast
import io
import re
import tokenize
from dataclasses import dataclass
from pathlib import Path

PRODUCT_ROOT = Path(__file__).resolve().parent.parent.parent
TESTS_DIRECTORY = PRODUCT_ROOT / "tests"
OLD_PRODUCT = "tracker" + "17"
INSTANCE_FOLDERS = ("products", "system", "core")
SWEEP_SKIPS = (".behave", ".venv", "__pycache__")
ENTRY_POINT_HEADER = "Entry point"
LANDED_ENTRY_POINTS = [
    f"domain/{word}.py"
    for word in (
        "projects",
        "tasks",
        "workflow",
        "priorities",
        "assignees",
        "labels",
        "due_dates",
        "comments",
        "filtering",
        "sorting",
        "summary",
    )
]
BOUND_DECISIONS = {1, 4, 7, 8, 9, 13, 14, 15, 16}

PATH = re.compile(r"(?<![\w/.<-])((?:[A-Za-z0-9_.-]+/)*[A-Za-z0-9_-]+\.(?:py|css|md|toml|txt))\b")
REQUIREMENT = re.compile(r"\b(?:NFR|FR|DR|AC|C)-\d+\b")
QUALITY_RULE = re.compile(r"\bQC-\d+\b")
DESIGN_ID = re.compile(r"\b(?:RT|SD|OB|SEC|TS|EX|SM|SF|MO|DC|FT)-\d+\b")
FDR_ID = re.compile(r"\b(?:R|PD|OOS)-\d+\b")
EXPERIENCE_ID = re.compile(r"\bUX-[A-Z]?\d+\b")
REVIEW_NOTE = re.compile(r"\bRN-\d+\b")
DECISION = re.compile(r"\bADR-(\d+)\b")
# A form between double quotes is a title a fixture gives a task, and no pointer.
OTHER_UNITS_FORMS = re.compile(r'(?<!")\b(?:CP-\d+|D-\d+|[PT]\d+)\b(?!")')
# A numbered section of "design" is a section of one of tracker17's change designs: tracker18's
# docs/DESIGN.md numbers none, and its SDD is cited as SDD.
CHANGE_DESIGN_SECTION = re.compile(r"\b[Dd]esign § \d+")
ID_RANGE = re.compile(r"\b([A-Z]+)-([A-Z]?)(\d+) to \1-\2(\d+)\b")
ANY_ID = re.compile(r"\b[A-Z]+-[A-Z]?\d+\b")
STATED_ID = re.compile(r"(?:\*\*|`|^\|\s*|\| )([A-Z]+-[A-Z]?\d+)\b", re.MULTILINE)
SRS_ENTRY = re.compile(r"^\s*- \*\*([A-Z]+-\d+):\*\*", re.MULTILINE)


def read(name: str) -> str:
    return (PRODUCT_ROOT / "docs" / name).read_text(encoding="utf-8")


def ids_and_ranges(text: str) -> set[str]:
    """Every identifier in the text, with each `X-a to X-b` range filled in."""
    found = set(ANY_ID.findall(text))
    for prefix, letter, first, last in ID_RANGE.findall(text):
        found |= {f"{prefix}-{letter}{number}" for number in range(int(first), int(last) + 1)}
    return found


def sentence_after(marker: str, text: str) -> str:
    """The words after the marker up to the first full stop that ends a sentence."""
    found = re.search(re.escape(marker) + r"(.*?)\.\s", text, re.DOTALL)
    return found.group(1) if found else ""


def table_cells(line: str) -> list[str]:
    return [cell.strip() for cell in line.strip().strip("|").split("|")]


def table_column(text: str, header: str) -> list[str]:
    """The cells of the column the header cell names, in the table that holds that header cell.

    Reading stops at the first line that is not a table row. A row shorter than the header is
    skipped. Nothing is returned when no table has the header cell.
    """
    lines = text.splitlines()
    for position, line in enumerate(lines):
        cells = table_cells(line) if line.lstrip().startswith("|") else []
        if header not in cells:
            continue
        column = cells.index(header)
        values = []
        for row in lines[position + 2 :]:
            if not row.lstrip().startswith("|"):
                break
            row_cells = table_cells(row)
            if len(row_cells) > column:
                values.append(row_cells[column].strip("`"))
        return values
    return []


def entry_points(text: str) -> list[str]:
    """The entry points of SDD § 4 TS-3's table, in row order."""
    return table_column(text, ENTRY_POINT_HEADER)


@dataclass(frozen=True)
class Records:
    """What the pointers are checked against: the product's own documents and tree."""

    product_root: Path
    srs: str
    nfdr: str
    sdd: str
    fdr: str
    uxd: str
    notes: str


def real_records() -> Records:
    documents = [read(name) for name in ("SRS.md", "nfdr.md", "SDD.md", "fdr.md", "UXD.md")]
    notes = "\n".join(
        path.read_text(encoding="utf-8") for path in sorted((PRODUCT_ROOT / "docs").glob("*.md"))
    )
    return Records(PRODUCT_ROOT, *documents, notes)


def srs_requirements(srs: str) -> set[str]:
    """Every requirement the SRS states in an entry of its own or carries in its § 3.1 table.

    The table's `Not carried` column is read by no one: an identifier only there is not stated.
    """
    known = set(SRS_ENTRY.findall(srs))
    lines = srs.splitlines()
    for position, line in enumerate(lines):
        cells = table_cells(line) if line.lstrip().startswith("|") else []
        if not any(cell.startswith("Carried as") for cell in cells):
            continue
        for row in lines[position + 2 :]:
            if not row.lstrip().startswith("|"):
                break
            for cell in table_cells(row)[1:3]:
                known |= ids_and_ranges(cell)
        break
    return known


def unknown_requirements(text: str, srs: str) -> list[str]:
    known = srs_requirements(srs)
    return [name for name in REQUIREMENT.findall(text) if name not in known]


def named_requirements(text: str) -> list[str]:
    return REQUIREMENT.findall(text)


def named_paths(text: str) -> list[str]:
    return PATH.findall(text)


def bad_paths(text: str, product_root: Path) -> list[str]:
    """The named paths that do not exist, or that lie inside tracker17's copy, in any spelling.

    A path under `data/` describes what the running tracker creates, and is no pointer. A path
    that begins `products/`, `system/` or `core/` is read from the instance root, and any other
    from the product root.
    """
    instance_root = product_root.parent.parent
    old_copy = (instance_root / "products" / OLD_PRODUCT).resolve()
    found = []
    for path in named_paths(text):
        if path.startswith("data/"):
            continue
        base = instance_root if path.split("/")[0] in INSTANCE_FOLDERS else product_root
        resolved = (base / path).resolve()
        if not resolved.exists() or resolved == old_copy or old_copy in resolved.parents:
            found.append(path)
    return found


def stated_ids(text: str) -> set[str]:
    """The identifiers a document states in an entry or a table row of its own."""
    return set(STATED_ID.findall(text))


def quality_rules(nfdr: str) -> set[str]:
    return stated_ids(nfdr) | ids_and_ranges(sentence_after("The carried entries are", nfdr))


def carried_ids(uxd: str) -> set[str]:
    """The identifiers the UXD's coverage table carries, carries with additions or restates.

    The table is the one whose header has a `Carried` cell. Its `Not carried` column is read by no
    one, as in the SRS's table.
    """
    known: set[str] = set()
    lines = uxd.splitlines()
    for position, line in enumerate(lines):
        cells = table_cells(line) if line.lstrip().startswith("|") else []
        if "Carried" not in cells:
            continue
        for row in lines[position + 2 :]:
            if not row.lstrip().startswith("|"):
                break
            for cell in table_cells(row)[1:4]:
                known |= ids_and_ranges(cell)
        break
    return known


def design_ids(sdd: str) -> set[str]:
    return stated_ids(sdd) | ids_and_ranges(sentence_after("under the same ID:", sdd))


def fdr_ids(fdr: str, sdd: str) -> set[str]:
    rows = " ".join(line for line in fdr.splitlines() if line.startswith("|"))
    return stated_ids(fdr) | ids_and_ranges(rows) | stated_ids(sdd)


def bad_decisions(text: str, product_root: Path) -> list[str]:
    """Decision pointers in the wrong form, or naming no record.

    A bare `ADR-<n>` names a file of the product's own `docs/adr/`. A tracker17 record is written
    with the product's name and `'s` before it, and only the nine records ADR-0001 says bind
    tracker18 may be named so.
    """
    found = []
    for match in DECISION.finditer(text):
        number, label = int(match.group(1)), match.group(0)
        qualified = re.search(rf"{OLD_PRODUCT}'s\s+$", text[: match.start()]) is not None
        if qualified and number not in BOUND_DECISIONS:
            found.append(f"{OLD_PRODUCT}'s {label}")
        elif not qualified and not list((product_root / "docs" / "adr").glob(f"{number:04d}-*.md")):
            found.append(label)
    return found


def stale_pointers(text: str, records: Records) -> list[str]:
    """Every pointer in the text that tracker18's records do not support, in a fixed order."""
    found = [f"path {path}" for path in bad_paths(text, records.product_root)]
    found += [name for name in unknown_requirements(text, records.srs)]
    checks = (
        (QUALITY_RULE, quality_rules(records.nfdr)),
        (DESIGN_ID, design_ids(records.sdd)),
        (FDR_ID, fdr_ids(records.fdr, records.sdd)),
        (EXPERIENCE_ID, stated_ids(records.uxd) | carried_ids(records.uxd)),
        (REVIEW_NOTE, stated_ids(records.notes)),
    )
    for pattern, known in checks:
        found += [name for name in pattern.findall(text) if name not in known]
    found += OTHER_UNITS_FORMS.findall(text)
    found += CHANGE_DESIGN_SECTION.findall(text)
    found += bad_decisions(text, records.product_root)
    return found


def docstring_of(path: Path) -> str:
    return ast.get_docstring(ast.parse(path.read_text(encoding="utf-8"))) or ""


def pointer_texts(source: str) -> list[tuple[int, str]]:
    """The line and text of every docstring and every comment in a Python source."""
    texts = []
    for node in ast.walk(ast.parse(source)):
        if isinstance(node, (ast.Module, ast.ClassDef, ast.FunctionDef, ast.AsyncFunctionDef)):
            first = node.body[0] if node.body else None
            if (
                isinstance(first, ast.Expr)
                and isinstance(first.value, ast.Constant)
                and isinstance(first.value.value, str)
            ):
                texts.append((first.lineno, first.value.value))
    for token in tokenize.generate_tokens(io.StringIO(source).readline):
        if token.type == tokenize.COMMENT:
            texts.append((token.start[0], token.string))
    return sorted(texts)


def python_files(root: Path) -> list[Path]:
    return [
        path
        for path in sorted(root.rglob("*.py"))
        if not set(SWEEP_SKIPS) & set(path.relative_to(root).parts[:-1])
    ]


def sweep(records: Records) -> list[str]:
    """One line for each stale pointer in every docstring and comment under the product root."""
    root = records.product_root
    findings = []
    for path in python_files(root):
        for line, text in pointer_texts(path.read_text(encoding="utf-8")):
            for finding in stale_pointers(text, records):
                findings.append(f"{path.relative_to(root)}:{line}: {finding}")
    return findings


def entry_findings(sdd: str, root: Path, listed: list[str]) -> list[str]:
    """What is wrong with the landed entry points, both ways, and with each listed entry's docstring."""
    rows = list(dict.fromkeys(entry_points(sdd)))
    if not rows:
        return ["the table under SDD § 4 TS-3 yields no row by its Entry point column"]
    found = [
        f"{entry} is listed as landed and is missing"
        for entry in listed
        if not (root / entry).is_file()
    ]
    found += [
        f"{row} exists and is not listed as landed"
        for row in rows
        if (root / row).is_file() and row not in listed
    ]
    for entry in listed:
        if not (root / entry).is_file():
            continue
        text = docstring_of(root / entry)
        paths = named_paths(text)
        if not named_requirements(text):
            found.append(f"{entry} names no requirement")
        for folder in ("application/", "web/", "tests/"):
            if not any(path.startswith(folder) for path in paths):
                found.append(f"{entry} names no path under {folder}")
    return found


def unnamed_test_modules(root: Path, records: Records) -> list[str]:
    """The test modules whose docstring names no requirement or acceptance criterion the SRS accepts."""
    known = srs_requirements(records.srs)
    return [
        str(module.relative_to(root))
        for module in sorted((root / "tests").rglob("test_*.py"))
        if not set(named_requirements(docstring_of(module))) & known
    ]


RECORDS = real_records()


def write(path: Path, text: str) -> Path:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8")
    return path


def small_product(directory: Path) -> Path:
    """A product root with a two-row decision log, under `products/` of its own instance."""
    root = directory / "products" / "tracker18"
    write(root / "docs" / "adr" / "0006-a-decision.md", "A decision.\n")
    write(root / "domain" / "projects.py", '"""A module."""\n')
    return root


def test_the_entry_point_reader_reads_fifteen_rows_and_eleven_are_landed() -> None:
    rows = entry_points(RECORDS.sdd)
    assert len(rows) == 15
    landed = [row for row in rows if (PRODUCT_ROOT / row).is_file()]
    assert landed == LANDED_ENTRY_POINTS
    assert entry_findings(RECORDS.sdd, PRODUCT_ROOT, LANDED_ENTRY_POINTS) == []


def test_a_renamed_entry_point_header_reads_no_row_and_fails() -> None:
    renamed = RECORDS.sdd.replace("| Entry point |", "| Starting point |")
    assert entry_points(renamed) == []
    assert entry_findings(renamed, PRODUCT_ROOT, LANDED_ENTRY_POINTS) == [
        "the table under SDD § 4 TS-3 yields no row by its Entry point column"
    ]


def test_deleting_a_landed_entry_point_fails(tmp_path: Path) -> None:
    for entry in LANDED_ENTRY_POINTS:
        if entry != "domain/labels.py":
            write(tmp_path / entry, '"""FR-10. application/a.py, web/b.py, tests/c.py."""\n')
    assert entry_findings(RECORDS.sdd, tmp_path, LANDED_ENTRY_POINTS) == [
        "domain/labels.py is listed as landed and is missing"
    ]


def test_a_landed_row_missing_from_the_listed_eleven_fails(tmp_path: Path) -> None:
    for entry in [*LANDED_ENTRY_POINTS, "domain/display.py"]:
        write(tmp_path / entry, '"""FR-10. application/a.py, web/b.py, tests/c.py."""\n')
    assert entry_findings(RECORDS.sdd, tmp_path, LANDED_ENTRY_POINTS) == [
        "domain/display.py exists and is not listed as landed"
    ]


def test_each_entry_names_a_requirement_an_application_a_web_and_a_tests_path(
    tmp_path: Path,
) -> None:
    assert entry_findings(RECORDS.sdd, PRODUCT_ROOT, LANDED_ENTRY_POINTS) == []
    for entry in LANDED_ENTRY_POINTS:
        write(tmp_path / entry, '"""A module that names nothing."""\n')
    findings = entry_findings(RECORDS.sdd, tmp_path, LANDED_ENTRY_POINTS)
    assert "domain/projects.py names no requirement" in findings
    assert "domain/projects.py names no path under application/" in findings
    assert "domain/projects.py names no path under web/" in findings
    assert "domain/projects.py names no path under tests/" in findings


def test_a_carried_requirement_passes_and_a_missing_one_fails() -> None:
    assert unknown_requirements("FR-10 and AC-15 and FR-40", RECORDS.srs) == []
    assert unknown_requirements("FR-41 and FR-10 and AC-21", RECORDS.srs) == ["FR-41", "AC-21"]


def test_a_path_into_tracker17s_copy_fails_though_the_file_exists(tmp_path: Path) -> None:
    root = small_product(tmp_path)
    write(tmp_path / "products" / OLD_PRODUCT / "domain" / "projects.py", '"""Theirs."""\n')
    into_the_copy = f"../{OLD_PRODUCT}/domain/projects.py"
    from_the_instance = f"products/{OLD_PRODUCT}/domain/projects.py"
    assert (root / into_the_copy).resolve().is_file()
    assert bad_paths(f"See {into_the_copy} and {from_the_instance}.", root) == [
        into_the_copy,
        from_the_instance,
    ]
    assert (
        bad_paths("See domain/projects.py and products/tracker18/domain/projects.py.", root) == []
    )


def test_every_test_module_names_a_requirement_or_acceptance_criterion(tmp_path: Path) -> None:
    assert unnamed_test_modules(PRODUCT_ROOT, RECORDS) == []
    write(tmp_path / "tests" / "test_named.py", '"""Checks FR-10."""\n')
    write(tmp_path / "tests" / "test_bare.py", "x = 1\n")
    write(tmp_path / "tests" / "test_unknown.py", '"""Checks FR-41."""\n')
    assert unnamed_test_modules(tmp_path, RECORDS) == [
        "tests/test_bare.py",
        "tests/test_unknown.py",
    ]


def test_the_sweep_refuses_a_missing_e2e_path_and_allows_a_data_path(tmp_path: Path) -> None:
    root = small_product(tmp_path)
    missing = "tests/" + "e2e/test_people.py"
    assert bad_paths(f"Checked in {missing}.", root) == [missing]
    assert bad_paths("The tracker writes data/tracker.json.", root) == []


def test_the_sweep_checks_identifiers_against_tracker18s_records() -> None:
    assert stale_pointers("SD-2 and SM-3, carried.", RECORDS) == []
    assert stale_pointers("QC-48 and QC-11.", RECORDS) == []
    assert stale_pointers("A change unit's D-6.", RECORDS) == ["D-6"]
    assert stale_pointers("Valued by the address (design § 3 C, D-6).", RECORDS) == [
        "D-6",
        "design § 3",
    ]
    assert stale_pointers("Design § 4 (form values) and design § 3 A.3.", RECORDS) == [
        "Design § 4",
        "design § 3",
    ]
    assert stale_pointers("SDD § 3, seam SM-5, and docs/DESIGN.md's Components.", RECORDS) == []
    assert stale_pointers("Rule CP-12 of tracker17's change spec.", RECORDS) == ["CP-12"]
    assert stale_pointers("Task T14 and P7.", RECORDS) == ["T14", "P7"]
    assert stale_pointers("SD-99.", RECORDS) == ["SD-99"]
    assert stale_pointers("UX-I5, UX-A3 and UX-F10, carried.", RECORDS) == []
    assert stale_pointers("UX-I3 to UX-I5.", RECORDS) == []
    assert stale_pointers("UX-I99 and UX-S99.", RECORDS) == ["UX-I99", "UX-S99"]
    assert stale_pointers('A task titled "T1" and one titled "P7".', RECORDS) == []


def test_the_sweep_checks_decision_pointers(tmp_path: Path) -> None:
    root = small_product(tmp_path)
    assert bad_decisions("ADR-0006 is a record of this product.", root) == []
    assert bad_decisions("ADR-0008 names no file here.", root) == ["ADR-0008"]
    assert bad_decisions(f"{OLD_PRODUCT}'s ADR-0014 binds this product.", root) == []
    assert bad_decisions(f"{OLD_PRODUCT}'s\n    ADR-0014 binds, broken across a line.", root) == []
    assert bad_decisions(f"{OLD_PRODUCT}'s ADR-0003 does not.", root) == [
        f"{OLD_PRODUCT}'s ADR-0003"
    ]


def test_every_docstring_and_comment_of_the_real_tree_passes_the_sweep() -> None:
    assert python_files(PRODUCT_ROOT)
    assert sweep(RECORDS) == []
