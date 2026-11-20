"""Layer-6 checks on the product's image build definitions: the forbidden steps, the base tags
and the image-name line.

Checks SRS NFR-11 (the end-to-end run needs a browser driver for each of the four browsers),
acceptance criterion AC-2 (the suite's end-to-end layer), constraint C-8 and constraint C-2. NFDR
QC-87 is the first check: no step of a build definition turns a signature or certificate check
off. QC-39 is the second: every `FROM` line names a base by a tag written in the file, and that
tag is not one its publisher moves with every build. QC-74 is the third: each definition names the
image it builds in one line, and the build command holds no name of its own. Each check reads the
definitions from disk, and each case plants a tree under a temporary directory to show the check
can fail, so a check that read nothing, or read the wrong files, would not pass. A definition is
read as a file only: no test builds or starts an image, reads the network or starts a process.
"""

from __future__ import annotations

import os
import re
from dataclasses import dataclass
from pathlib import Path

import pytest

PRODUCT_ROOT = Path(__file__).resolve().parent.parent.parent
SKIPPED_FOLDERS = frozenset({".git", "__pycache__", ".mypy_cache", ".ruff_cache", ".pytest_cache"})
VIRTUAL_ENVIRONMENTS = (".venv", ".behave/.venv")
DEFINITION_NAMES = ("dockerfile", "containerfile")
FORBIDDEN_SUBSTRINGS = (
    "--allow-unauthenticated",
    "--nogpgcheck",
    "--no-check-certificate",
    "--insecure",
    "--allow-insecure-repositories",
    "allowinsecurerepositories",
    "allowunauthenticated",
)
TRUSTED_OPTION = re.compile(r"\[[^\]]*\btrusted=yes\b[^\]]*\]", re.IGNORECASE)
TRUSTED_FIELD = re.compile(r"\btrusted:\s*yes\b", re.IGNORECASE)
# An invocation ends at `&&`, `||`, `;`, `|` or the end of a heredoc line, never at a lone `&`,
# which a quoted URL's query string holds; `forbidden_reasons` joins continued lines first.
CURL_INVOCATION = re.compile(r"\bcurl\b((?:[^&|;\n]|&(?!&))*)")
LINE_CONTINUATION = re.compile(r"\\[ \t]*\n")
SHORT_OPTION_CLUSTER = re.compile(r"-[A-Za-z]+")
HEREDOC_MARK = re.compile(r"<<(-?)\s*(?:\"(\w+)\"|'(\w+)'|(\w+))")
# The build command counts the lines that start with exactly this marker, so a line spaced any
# other way before the colon is no name line here either.
IMAGE_NAME_MARKER = "# tracker18-image:"
IMAGE_NAME_LINE = re.compile(rf"^{re.escape(IMAGE_NAME_MARKER)}\s*(.*?)\s*$")
IMAGE_NAME = re.compile(r"^[^/:\s]*tracker18[^/:\s]*:[^/:\s]+$")
REFUSED_TAGS = frozenset(
    {
        "latest",
        "stable",
        "beta",
        "dev",
        "nightly",
        "testing",
        "unstable",
        "sid",
        "edge",
        "canary",
        "rolling",
    }
)
STAGE_REFERENCE_EXEMPT = "scratch"
THE_TWO_DEFINITIONS = ["images/chrome/Dockerfile", "images/firefox/Dockerfile"]


class NoDefinition(Exception):
    """The walk found no build definition, so a pass would prove nothing."""


@dataclass(frozen=True)
class Step:
    """One instruction of a definition with its continuation lines and any heredoc body."""

    path: str
    line: int
    text: str


def is_definition_name(name: str) -> bool:
    lowered = name.lower()
    return (
        lowered in DEFINITION_NAMES
        or lowered.endswith(tuple(f".{kind}" for kind in DEFINITION_NAMES))
        or lowered.startswith(tuple(f"{kind}." for kind in DEFINITION_NAMES))
    )


def definitions(root: Path = PRODUCT_ROOT) -> list[Path]:
    """Every build definition under `root`, as paths relative to `root`, found from disk.

    Skips the root `.venv/`, `.behave/.venv/`, `.git/` and the compiled and cache folders at any
    depth. A walk that finds none raises `NoDefinition`.
    """
    found: list[Path] = []
    for directory, subdirectories, files in os.walk(root):
        relative = Path(directory).relative_to(root)
        subdirectories[:] = sorted(
            name
            for name in subdirectories
            if name not in SKIPPED_FOLDERS
            and (relative / name).as_posix() not in VIRTUAL_ENVIRONMENTS
        )
        found += [relative / name for name in sorted(files) if is_definition_name(name)]
    if not found:
        raise NoDefinition(f"no build definition under {root}")
    return found


def heredoc_terminators(text: str) -> list[tuple[str, bool]]:
    """Each heredoc word an instruction line opens, and whether tabs may precede its end."""
    return [
        (quoted_double or quoted_single or bare, dash == "-")
        for dash, quoted_double, quoted_single, bare in HEREDOC_MARK.findall(text)
    ]


def is_comment(line: str) -> bool:
    return line.strip().startswith("#")


def read_steps(path: str, source: str) -> list[Step]:
    """The steps of one definition.

    A comment line is no step; inside a continuation the engine skips it, so it is skipped there
    too. A line ending in a backslash joins the next. A heredoc body, comment lines included,
    belongs to the step that opens it.
    """
    lines = source.splitlines()
    steps: list[Step] = []
    index = 0
    while index < len(lines):
        if not lines[index].strip() or is_comment(lines[index]):
            index += 1
            continue
        first = index + 1
        parts: list[str] = []
        while True:
            body = lines[index].rstrip()
            index += 1
            if not body.endswith("\\"):
                parts.append(body)
                break
            parts.append(body[:-1])
            while index < len(lines) and (not lines[index].strip() or is_comment(lines[index])):
                index += 1
            if index >= len(lines):
                break
        text = " ".join(parts)
        for word, tabs_allowed in heredoc_terminators(text):
            body_lines: list[str] = []
            while index < len(lines):
                candidate = lines[index]
                index += 1
                if (candidate.lstrip("\t") if tabs_allowed else candidate) == word:
                    break
                body_lines.append(candidate)
            text = "\n".join([text, *body_lines])
        steps.append(Step(path, first, text))
    return steps


def steps_of(root: Path) -> list[Step]:
    return [
        step
        for relative in definitions(root)
        for step in read_steps(relative.as_posix(), (root / relative).read_text(encoding="utf-8"))
    ]


def forbidden_reasons(text: str) -> list[str]:
    """Each way a step turns a signature or certificate check off (NFDR QC-87)."""
    lowered = text.lower()
    reasons = [form for form in FORBIDDEN_SUBSTRINGS if form in lowered]
    if TRUSTED_OPTION.search(text):
        reasons.append("trusted=yes in an option list")
    if TRUSTED_FIELD.search(text):
        reasons.append("Trusted: yes")
    for invocation in CURL_INVOCATION.findall(LINE_CONTINUATION.sub(" ", text)):
        if any(
            SHORT_OPTION_CLUSTER.fullmatch(token) and "k" in token for token in invocation.split()
        ):
            reasons.append("curl -k")
    return reasons


def forbidden_steps(root: Path = PRODUCT_ROOT) -> list[str]:
    """One finding for each step of each definition that holds a forbidden form."""
    return [
        f"{step.path}:{step.line}: {reason}"
        for step in steps_of(root)
        for reason in forbidden_reasons(step.text)
    ]


def refused_base(reference: str) -> bool:
    """Whether a `FROM` reference names no base by a written tag, or by a tag that moves."""
    if "$" in reference:
        return True
    without_digest = reference.split("@", 1)[0]
    last_piece = without_digest.rsplit("/", 1)[-1]
    if ":" not in last_piece:
        return True
    return last_piece.rsplit(":", 1)[1].lower() in REFUSED_TAGS


def refused_from_lines(root: Path = PRODUCT_ROOT) -> list[str]:
    """One finding for each `FROM` line whose base is refused (NFDR QC-39).

    A reference to an earlier stage of the same file, and `scratch`, pull no image and are no base.
    """
    findings: list[str] = []
    stages: set[str] = set()
    current = ""
    for step in steps_of(root):
        if step.path != current:
            current, stages = step.path, set()
        tokens = step.text.split()
        if not tokens or tokens[0].lower() != "from":
            continue
        rest = [token for token in tokens[1:] if not token.startswith("--")]
        if not rest:
            findings.append(f"{step.path}:{step.line}: FROM names no base")
            continue
        reference = rest[0]
        is_stage = reference.lower() in stages or reference.lower() == STAGE_REFERENCE_EXEMPT
        if len(rest) >= 3 and rest[1].lower() == "as":
            stages.add(rest[2].lower())
        if not is_stage and refused_base(reference):
            findings.append(f"{step.path}:{step.line}: FROM {reference} is refused")
    return findings


def image_names(root: Path) -> dict[str, list[str]]:
    """Each definition's image-name lines, by definition path."""
    names: dict[str, list[str]] = {}
    for relative in definitions(root):
        lines = (root / relative).read_text(encoding="utf-8").splitlines()
        names[relative.as_posix()] = [
            match.group(1) for line in lines if (match := IMAGE_NAME_LINE.match(line))
        ]
    return names


def image_name_findings(root: Path = PRODUCT_ROOT) -> list[str]:
    """One finding for each definition with no image-name line, two, or a name that is no
    tracker18 image name: a tag, `tracker18` in the repository part and no `/`."""
    findings: list[str] = []
    for path, names in image_names(root).items():
        if len(names) != 1:
            findings.append(f"{path}: holds {len(names)} image-name lines, not one")
        findings += [
            f"{path}: image name {name!r} is no tracker18 name"
            for name in names
            if not IMAGE_NAME.match(name)
        ]
    return findings


def plant(root: Path, relative: str, source: str) -> Path:
    target = root / relative
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text(source, encoding="utf-8")
    return target


CLEAN_DEFINITION = (
    "# tracker18-image: tracker18-chrome:e2e\n"
    "FROM debian:trixie-20261104-slim\n"
    "RUN apt-get update && apt-get install -y curl\n"
)


def planted(tmp_path: Path, source: str) -> Path:
    plant(tmp_path, "images/x/Dockerfile", source)
    return tmp_path


def test_no_committed_definition_holds_a_forbidden_step():
    assert forbidden_steps(PRODUCT_ROOT) == []


def test_no_committed_from_line_is_refused():
    assert refused_from_lines(PRODUCT_ROOT) == []


def test_exactly_two_definitions_are_committed():
    assert [path.as_posix() for path in definitions(PRODUCT_ROOT)] == THE_TWO_DEFINITIONS


def test_each_definition_holds_exactly_one_image_name_line():
    names = image_names(PRODUCT_ROOT)
    assert all(len(found) == 1 for found in names.values())
    assert len({found[0] for found in names.values()}) == len(names)


def test_each_image_name_has_a_tag_a_tracker18_repository_part_and_no_slash():
    assert image_name_findings(PRODUCT_ROOT) == []
    for found in image_names(PRODUCT_ROOT).values():
        repository, _, tag = found[0].partition(":")
        assert "tracker18" in repository
        assert "/" not in found[0]
        assert tag


def test_the_finder_reads_each_definition_name_form(tmp_path):
    forms = [
        "Dockerfile",
        "Containerfile",
        "x.Dockerfile",
        "x.Containerfile",
        "Dockerfile.x",
        "Containerfile.x",
        "lower/dockerfile",
    ]
    for form in forms:
        plant(tmp_path, f"found/{form}", "FROM debian:13.7\n")
    plant(tmp_path, "found/notes.txt", "FROM debian:13.7\n")
    assert sorted(path.name for path in definitions(tmp_path)) == sorted(
        form.rsplit("/", 1)[-1] for form in forms
    )


def test_the_finder_skips_the_folders_it_is_told_to_skip(tmp_path):
    plant(tmp_path, "images/Dockerfile", "FROM debian:13.7\n")
    skipped_folders = (
        ".venv",
        ".behave/.venv",
        ".git",
        "tests/__pycache__",
        "tests/.mypy_cache",
        "tests/.ruff_cache",
        "tests/.pytest_cache",
    )
    for skipped in skipped_folders:
        plant(tmp_path, f"{skipped}/Dockerfile", "FROM debian:latest\n")
    assert [path.as_posix() for path in definitions(tmp_path)] == ["images/Dockerfile"]


PLANTED_FORBIDDEN_STEPS = [
    pytest.param(
        "RUN apt-get install --allow-unauthenticated chromium\n", id="allow-unauthenticated"
    ),
    pytest.param("RUN apt-get update --nogpgcheck\n", id="nogpgcheck"),
    pytest.param(
        "RUN wget --no-check-certificate https://example.invalid/x\n", id="no-check-certificate"
    ),
    pytest.param("RUN pip install --insecure x\n", id="insecure"),
    pytest.param(
        "RUN echo 'deb [trusted=yes] https://example.invalid/ stable main' > /x.list\n",
        id="trusted-alone",
    ),
    pytest.param(
        'RUN echo "deb [arch=arm64 trusted=yes] https://dl.google.com/linux/chrome/deb/ '
        'stable main"'
        " > /etc/apt/sources.list.d/c.list\n",
        id="trusted-among-options",
    ),
    pytest.param(
        "RUN echo 'deb [ trusted=yes ] https://example.invalid/ stable main' > /x.list\n",
        id="trusted-spaced",
    ),
    pytest.param("RUN curl -k https://example.invalid/x\n", id="curl-k"),
    pytest.param("RUN curl -fsSLk https://example.invalid/x\n", id="curl-cluster-with-k"),
    pytest.param(
        "RUN curl -fsSL \\\n    -k https://example.invalid/x\n", id="curl-k-on-a-continuation-line"
    ),
    pytest.param(
        'RUN curl -fsSL "https://example.invalid/x?a=1&b=2" -k -o /x\n',
        id="curl-k-after-an-ampersand-in-its-url",
    ),
    pytest.param(
        "RUN <<EOF\ncurl -fsSL \\\n  -k https://example.invalid/x\nEOF\n",
        id="curl-k-on-a-continued-line-of-a-heredoc-body",
    ),
    pytest.param(
        "RUN apt-get install --allow-unauthenticated chromium\n", id="example-allow-unauthenticated"
    ),
    pytest.param(
        "RUN curl -fsSL https://example.invalid/a && \\\n    apt-get update --nogpgcheck\n",
        id="continuation-line",
    ),
    pytest.param("RUN <<EOF\nset -e\napt-get update --nogpgcheck\nEOF\n", id="heredoc-body"),
    pytest.param(
        "RUN apt-get update --allow-insecure-repositories\n", id="added-allow-insecure-repositories"
    ),
    pytest.param(
        "RUN echo 'Acquire::AllowInsecureRepositories true;' > /etc/apt/apt.conf.d/x\n",
        id="added-allow-insecure-config",
    ),
    pytest.param(
        "RUN echo 'APT::Get::AllowUnauthenticated true;' > /etc/apt/apt.conf.d/x\n",
        id="added-allow-unauthenticated-config",
    ),
    pytest.param("RUN <<EOF\nTypes: deb\nTrusted: yes\nEOF\n", id="added-deb822-trusted-field"),
]


@pytest.mark.parametrize("step", PLANTED_FORBIDDEN_STEPS)
def test_a_planted_forbidden_flag_is_found(tmp_path, step):
    """Each finding names the definition and the line of the step."""
    findings = forbidden_steps(planted(tmp_path, f"FROM debian:13.7\n{step}"))
    assert findings
    assert all(finding.startswith("images/x/Dockerfile:2:") for finding in findings)


def test_a_forbidden_flag_on_a_comment_line_is_no_finding(tmp_path):
    source = "FROM debian:13.7\n# never use --insecure here\nRUN true\n"
    assert forbidden_steps(planted(tmp_path, source)) == []


def test_a_forbidden_flag_on_a_comment_line_inside_a_continuation_is_dropped(tmp_path):
    source = (
        "FROM debian:13.7\nRUN apt-get update && \\\n"
        "    # --insecure\n    apt-get install -y curl\n"
    )
    assert forbidden_steps(planted(tmp_path, source)) == []


def test_a_forbidden_flag_on_a_comment_line_inside_a_heredoc_body_is_a_finding(tmp_path):
    source = "FROM debian:13.7\nRUN <<EOF\n# --insecure\ntrue\nEOF\n"
    assert forbidden_steps(planted(tmp_path, source)) == ["images/x/Dockerfile:2: --insecure"]


def test_a_heredoc_body_closed_by_a_tab_indented_word_ends_at_that_line(tmp_path):
    source = "FROM debian:13.7\nRUN <<-EOF\n\ttrue\n\tEOF\nRUN apt-get update --nogpgcheck\n"
    assert forbidden_steps(planted(tmp_path, source)) == ["images/x/Dockerfile:5: --nogpgcheck"]


def test_a_curl_without_k_in_its_short_options_passes(tmp_path):
    source = "FROM debian:13.7\nRUN curl -fsSL https://example.invalid/x\n"
    assert forbidden_steps(planted(tmp_path, source)) == []


def test_a_k_option_on_another_command_is_no_curl_k(tmp_path):
    source = "FROM debian:13.7\nRUN curl -fsSL https://example.invalid/x && tar -xzk\n"
    assert forbidden_steps(planted(tmp_path, source)) == []


def test_a_k_option_on_the_next_line_of_a_heredoc_body_is_no_curl_k(tmp_path):
    """A line of a heredoc body is a command of its own, so `-k` there is not curl's."""
    source = "FROM debian:13.7\nRUN <<EOF\ncurl -fsSL https://example.invalid/x\ntar -xzk\nEOF\n"
    assert forbidden_steps(planted(tmp_path, source)) == []


def test_a_long_option_holding_k_is_no_curl_k(tmp_path):
    source = "FROM debian:13.7\nRUN curl --keepalive-time 5 https://example.invalid/x\n"
    assert forbidden_steps(planted(tmp_path, source)) == []


def test_a_clean_planted_definition_passes_every_check(tmp_path):
    root = planted(tmp_path, CLEAN_DEFINITION)
    assert forbidden_steps(root) == []
    assert refused_from_lines(root) == []
    assert image_name_findings(root) == []


PLANTED_REFUSED_FROM_LINES = [
    pytest.param("FROM debian\n", id="no-tag"),
    pytest.param("FROM debian:latest\n", id="latest"),
    pytest.param("FROM selenium/standalone-chrome:stable\n", id="stable"),
    pytest.param("FROM selenium/standalone-chrome:beta\n", id="beta"),
    pytest.param("FROM selenium/standalone-chrome:dev\n", id="dev"),
    pytest.param("FROM firefox:nightly\n", id="nightly"),
    pytest.param("FROM ${BASE}\n", id="braced-argument"),
    pytest.param("ARG BASE=debian:13.7-slim\nFROM ${BASE}\n", id="argument-with-a-default"),
    pytest.param("FROM $BASE\n", id="bare-argument"),
    pytest.param("FROM debian:${TAG}\n", id="argument-in-the-tag"),
    pytest.param("FROM ${REGISTRY}/debian:13.7\n", id="argument-before-a-written-tag"),
    pytest.param("FROM debian@sha256:" + "a" * 64 + "\n", id="digest-with-no-tag"),
    pytest.param("FROM debian:latest@sha256:" + "a" * 64 + "\n", id="moving-tag-with-a-digest"),
    pytest.param("FROM localhost:5000/debian\n", id="port-colon-is-no-tag"),
    pytest.param("from debian:latest\n", id="lower-case-keyword"),
    pytest.param("FROM debian:testing\n", id="added-testing"),
    pytest.param("FROM debian:unstable\n", id="added-unstable"),
    pytest.param("FROM debian:sid\n", id="added-sid"),
    pytest.param("FROM alpine:edge\n", id="added-edge"),
    pytest.param("FROM x/y:canary\n", id="added-canary"),
    pytest.param("FROM x/y:rolling\n", id="added-rolling"),
]


@pytest.mark.parametrize("source", PLANTED_REFUSED_FROM_LINES)
def test_a_planted_refused_from_line_is_found(tmp_path, source):
    """Each finding names the definition and the line; the refused `FROM` is each source's last."""
    findings = refused_from_lines(planted(tmp_path, source))
    assert len(findings) == 1
    assert findings[0].startswith(f"images/x/Dockerfile:{source.count(chr(10))}:")


PLANTED_UNREFUSED_FROM_LINES = [
    pytest.param("FROM selenium/standalone-chrome:4.52.0-20261101\n", id="dated-tag"),
    pytest.param(
        "FROM debian:trixie-20261104-slim@sha256:" + "a" * 64 + "\n", id="tag-with-a-digest"
    ),
    pytest.param("FROM localhost:5000/debian:13.7\n", id="registry-port-and-tag"),
    pytest.param(
        "FROM selenium/standalone-chrome:4.52.0-20261101 AS build-stage\nFROM build-stage\n",
        id="earlier-stage",
    ),
    pytest.param("FROM scratch\n", id="scratch"),
    pytest.param("FROM --platform=linux/amd64 debian:13.7\n", id="platform-flag"),
]


@pytest.mark.parametrize("source", PLANTED_UNREFUSED_FROM_LINES)
def test_a_planted_unrefused_from_line_passes(tmp_path, source):
    assert refused_from_lines(planted(tmp_path, source)) == []


PLANTED_BAD_IMAGE_NAMES = [
    pytest.param("# tracker18-image: someone/tracker18-chrome:e2e\nFROM debian:13.7\n", id="slash"),
    pytest.param("# tracker18-image: chrome-images:e2e\nFROM debian:13.7\n", id="no-tracker18"),
    pytest.param("# tracker18-image: tracker18-chrome\nFROM debian:13.7\n", id="no-tag"),
    pytest.param("FROM debian:13.7\n", id="no-name-line"),
    pytest.param(
        "# tracker18-image: tracker18-a:e2e\n"
        "# tracker18-image: tracker18-b:e2e\n"
        "FROM debian:13.7\n",
        id="two-name-lines",
    ),
    pytest.param(
        "#tracker18-image: tracker18-chrome:e2e\nFROM debian:13.7\n", id="no-space-after-the-hash"
    ),
    pytest.param(
        "#  tracker18-image: tracker18-chrome:e2e\nFROM debian:13.7\n",
        id="two-spaces-after-the-hash",
    ),
    pytest.param(
        "  # tracker18-image: tracker18-chrome:e2e\nFROM debian:13.7\n", id="indented-name-line"
    ),
]


@pytest.mark.parametrize("source", PLANTED_BAD_IMAGE_NAMES)
def test_a_planted_bad_image_name_is_found(tmp_path, source):
    findings = image_name_findings(planted(tmp_path, source))
    assert findings
    assert all(finding.startswith("images/x/Dockerfile:") for finding in findings)


@pytest.mark.parametrize(
    "line",
    [
        pytest.param("# tracker18-image: tracker18-chrome:e2e", id="one-space"),
        pytest.param("# tracker18-image:tracker18-chrome:e2e", id="no-space-after-the-colon"),
        pytest.param("# tracker18-image:   tracker18-chrome:e2e  ", id="spaces-around-the-name"),
    ],
)
def test_a_planted_good_image_name_passes(tmp_path, line):
    """The line starts `# tracker18-image:`, as the build command reads it, with any spacing after
    the colon."""
    source = f"{line}\nFROM debian:13.7\n"
    assert image_name_findings(planted(tmp_path, source)) == []


@pytest.mark.parametrize("check", [forbidden_steps, refused_from_lines, image_name_findings])
def test_a_tree_with_no_definition_fails_each_check(tmp_path, check):
    plant(tmp_path, "images/notes.txt", "no definition here\n")
    with pytest.raises(NoDefinition):
        check(tmp_path)
