"""The steps of ka-desk's scenarios. Each reaches ka-desk through its test build's page in headless
Chromium (`features/ka_desk.py`), and looks at what that page shows, at the files the scenario's own
Mac holds, and at what the test build's fake folder chooser and fake help service were handed.

The words a step looks for on the screen are only the ones the change's spec pins: the labels
"Choose an instance folder…", "Choose KensaiApp's folder…", "Check again", "Remove from the list",
"Copy path", "Copied", "Missing", the heading "Add a KensaiApp instance", the three tool names and
KensaiApp's address. Every other sentence on the screen is the change's text, and no step names it.
"""

from __future__ import annotations

import re
import time

from behave import given, then, when
from behave.runner import Context
from ka_desk import (
    ENV_TOKEN,
    KENSAIAPP_ADDRESS,
    LOOPBACK_HOSTS,
    FONT_HOSTS,
    PROJECT_STATE_WORDS,
    SHELL_TOKEN,
    TOOL_PROGRAMS,
    WAITING_COLOURS,
    Desk,
    new_desk,
    snapshot,
)
from playwright.sync_api import Locator, Page, expect

CHOOSE_INSTANCE = "Choose an instance folder…"
CHOOSE_CORE = "Choose KensaiApp's folder…"
CHECK_AGAIN = "Check again"
REMOVE = "Remove from the list"
COPY_PATH = "Copy path"
COPIED = "Copied"
FIRST_USE_HEADING = "Add a KensaiApp instance"

SCREEN_TIMEOUT_MS = 60_000
LONG_TIMEOUT_MS = 180_000
MAX_TABS = 40

TOOLS = tuple(TOOL_PROGRAMS)


# ---------------------------------------------------------------------------------------------
# Helpers


def desk(context: Context) -> Desk:
    if not hasattr(context, "desk"):
        context.desk = new_desk()
        context.add_cleanup(context.desk.clean_up)
    return context.desk


def page(context: Context) -> Page:
    current = desk(context).page
    assert current is not None, "ka-desk is not open."
    return current


def button(on: Page, label: str) -> Locator:
    return on.get_by_role("button", name=label, exact=True)


def body_text(on: Page) -> str:
    return on.locator("body").inner_text()


def named(text: str, tool: str) -> bool:
    return re.search(rf"(?<![\w.-]){re.escape(tool)}(?![\w.-])", text) is not None


def wait_for_first_use(on: Page, timeout: int = SCREEN_TIMEOUT_MS) -> None:
    expect(on.get_by_role("heading", name=FIRST_USE_HEADING)).to_be_visible(timeout=timeout)
    expect(button(on, CHOOSE_INSTANCE)).to_be_visible(timeout=timeout)
    expect(button(on, CHECK_AGAIN)).to_have_count(0)
    expect(button(on, CHOOSE_CORE)).to_have_count(0)
    expect(button(on, REMOVE)).to_have_count(0)


def wait_for_missing_tools(on: Page, timeout: int = SCREEN_TIMEOUT_MS) -> None:
    expect(button(on, CHECK_AGAIN)).to_be_visible(timeout=timeout)
    expect(button(on, CHOOSE_INSTANCE)).to_have_count(0)
    expect(button(on, CHOOSE_CORE)).to_have_count(0)
    expect(button(on, REMOVE)).to_have_count(0)


def wait_for_core_choosing(on: Page, name: str, timeout: int = SCREEN_TIMEOUT_MS) -> None:
    expect(button(on, CHOOSE_CORE)).to_be_visible(timeout=timeout)
    expect(button(on, CHOOSE_CORE)).to_be_enabled(timeout=timeout)
    expect(button(on, REMOVE)).to_be_visible(timeout=timeout)
    expect(button(on, CHOOSE_INSTANCE)).to_have_count(0)
    expect(button(on, CHECK_AGAIN)).to_have_count(0)
    expect(on.locator("body")).to_contain_text(name, timeout=timeout)


def wait_for_project_list(on: Page, timeout: int = SCREEN_TIMEOUT_MS) -> None:
    expect(button(on, REMOVE).first).to_be_visible(timeout=timeout)
    expect(button(on, CHOOSE_CORE)).to_have_count(0)
    expect(button(on, CHOOSE_INSTANCE)).to_have_count(0)
    expect(button(on, CHECK_AGAIN)).to_have_count(0)


def press_tab_until(on: Page, label: str, last: bool = False) -> None:
    target = button(on, label).last if last else button(on, label).first
    for _ in range(MAX_TABS):
        on.keyboard.press("Tab")
        if target.evaluate("element => element === document.activeElement"):
            return
    raise AssertionError(f'Tab never brought focus to "{label}" in {MAX_TABS} presses.')


def no_running_animation(on: Page) -> None:
    running = on.evaluate(
        "() => document.getAnimations().filter(a => a.playState === 'running').length"
    )
    assert running == 0, f"{running} animations are running."


def no_waiting_colour(on: Page) -> None:
    found = on.evaluate(
        """(colours) => {
            const properties = ['color', 'background-color', 'border-top-color',
              'border-right-color', 'border-bottom-color', 'border-left-color',
              'outline-color', 'fill', 'stroke', 'text-decoration-color'];
            const found = [];
            for (const element of document.querySelectorAll('*')) {
              const style = getComputedStyle(element);
              for (const property of properties) {
                const value = style.getPropertyValue(property);
                if (colours.some(colour => value.includes(colour))) {
                  found.push(`${element.tagName} ${property} ${value}`);
                }
              }
            }
            return found;
        }""",
        list(WAITING_COLOURS),
    )
    assert not found, f"A waiting colour is used: {found[:10]}"


def targets_at_least_44(on: Page) -> None:
    small = []
    for locator in (on.get_by_role("button"), on.get_by_role("link")):
        for index in range(locator.count()):
            control = locator.nth(index)
            if not control.is_visible():
                continue
            box = control.bounding_box()
            if box is None or box["width"] < 44 or box["height"] < 44:
                small.append((control.inner_text(), box))
    assert not small, f"These targets are smaller than 44 by 44 CSS pixels: {small}"


def no_horizontal_scroll(on: Page) -> None:
    widths = on.evaluate(
        "() => [document.documentElement.scrollWidth, document.documentElement.clientWidth]"
    )
    assert widths[0] <= widths[1], f"The screen scrolls horizontally: {widths}"


def button_names(on: Page) -> list[str]:
    names = []
    buttons = on.get_by_role("button")
    for index in range(buttons.count()):
        control = buttons.nth(index)
        if control.is_visible():
            names.append(
                control.evaluate(
                    "element => (element.getAttribute('aria-label') || element.innerText).trim()"
                )
            )
    return names


def focused_button_name(on: Page) -> str | None:
    return on.evaluate(
        """() => {
            const element = document.activeElement;
            if (!element || element === document.body) return null;
            const role = element.getAttribute('role');
            if (element.tagName !== 'BUTTON' && role !== 'button') return null;
            return (element.getAttribute('aria-label') || element.innerText).trim();
        }"""
    )


# ---------------------------------------------------------------------------------------------
# Given — the scenario's Mac


@given("a Mac whose login shell's PATH holds Claude Code, git and uv")
def login_path_holds_every_tool(context: Context) -> None:
    mac = desk(context)
    mac.put_tools(mac.login_path_folder, TOOLS)


@given('a Mac whose login shell\'s PATH holds every tool but "{tool}"')
def login_path_holds_every_tool_but(context: Context, tool: str) -> None:
    assert tool in TOOLS, tool
    mac = desk(context)
    mac.put_tools(mac.login_path_folder, [name for name in TOOLS if name != tool])


@given('a Mac whose login shell\'s PATH holds every tool, with "{tool}" a file that is not executable')
def login_path_holds_a_tool_not_executable(context: Context, tool: str) -> None:
    mac = desk(context)
    mac.put_tools(mac.login_path_folder, [name for name in TOOLS if name != tool])
    mac.put_tool_not_executable(mac.login_path_folder, tool)


@given("the PATH ka-desk is opened with holds Claude Code, git and uv")
def start_path_holds_every_tool(context: Context) -> None:
    mac = desk(context)
    mac.put_tools(mac.start_path_folder, TOOLS)


@given('the PATH ka-desk is opened with holds every tool but "{tool}"')
def start_path_holds_every_tool_but(context: Context, tool: str) -> None:
    mac = desk(context)
    mac.put_tools(mac.start_path_folder, [name for name in TOOLS if name != tool])


@given("the PATH ka-desk is opened with holds no tool")
def start_path_holds_no_tool(context: Context) -> None:
    desk(context).start_path_folder.mkdir(parents=True, exist_ok=True)


@given("the login shell exits with an error")
def login_shell_fails(context: Context) -> None:
    desk(context).login_shell_mode = "fails"


@given("the login shell never exits")
def login_shell_never_exits(context: Context) -> None:
    desk(context).login_shell_mode = "never-exits"


# --- folders the owner can choose


@given('a folder "{name}" that holds no KensaiApp')
def a_plain_folder(context: Context, name: str) -> None:
    desk(context).folder(name).mkdir(parents=True, exist_ok=True)


@given('a KensaiApp core folder "{name}"')
def a_core_folder(context: Context, name: str) -> None:
    mac = desk(context)
    mac.make_core(mac.folder(name))


@given('a folder "{name}" that holds tools/locked_python.sh but no mcp/kensaiapp_server.py')
def a_half_core_folder(context: Context, name: str) -> None:
    mac = desk(context)
    mac.make_core(mac.folder(name), entries=("tools/locked_python.sh",))


@given('a host instance "{name}" whose core/ folder holds KensaiApp')
def a_host_instance(context: Context, name: str) -> None:
    mac = desk(context)
    mac.make_core(mac.folder(name) / "core")


@given('a host instance "{name}" whose core/ folder lacks mcp/kensaiapp_server.py')
def a_host_instance_with_half_core(context: Context, name: str) -> None:
    mac = desk(context)
    mac.make_core(mac.folder(name) / "core", entries=("tools/locked_python.sh",))


@given('an instance "{name}" whose .env reads:')
def an_instance_with_env(context: Context, name: str) -> None:
    mac = desk(context)
    assert context.text is not None
    mac.write_env(mac.folder(name), context.text + "\n")


@given('the instance "{name}" also holds a core/ folder that holds KensaiApp')
@when('the instance "{name}" is given a core/ folder that holds KensaiApp')
def instance_also_holds_core(context: Context, name: str) -> None:
    mac = desk(context)
    mac.make_core(mac.folder(name) / "core")


@given('the instance "{name}" also holds a core/ folder that lacks mcp/kensaiapp_server.py')
def instance_also_holds_half_core(context: Context, name: str) -> None:
    mac = desk(context)
    mac.make_core(mac.folder(name) / "core", entries=("tools/locked_python.sh",))


@when('the .env of "{name}" is made to read:')
def env_is_made_to_read(context: Context, name: str) -> None:
    mac = desk(context)
    assert context.text is not None
    mac.write_env(mac.folder(name), context.text + "\n")


@given('the folders "{first}" and "{second}" are noted as they are')
@given('the folder "{first}" is noted as it is')
def folders_are_noted(context: Context, first: str, second: str | None = None) -> None:
    mac = desk(context)
    for name in (first, second):
        if name is not None:
            mac.take_snapshot(name)


@when('the folder "{name}" is deleted')
@given('the folder "{name}" is deleted')
def folder_is_deleted(context: Context, name: str) -> None:
    import shutil

    shutil.rmtree(desk(context).folder(name))


# --- ka-desk opened, quit and used


@given("ka-desk is opened")
@when("ka-desk is opened")
def ka_desk_is_opened(context: Context) -> None:
    desk(context).open()


@when("ka-desk is opened with reduced motion")
def ka_desk_is_opened_with_reduced_motion(context: Context) -> None:
    mac = desk(context)
    mac.reduced_motion = True
    mac.open()


@when("ka-desk is opened in a window {width:d} CSS pixels wide")
def ka_desk_is_opened_narrow(context: Context, width: int) -> None:
    mac = desk(context)
    mac.viewport_width = width
    mac.open()


@when("ka-desk is opened with both font hosts {behaviour}")
def ka_desk_is_opened_without_fonts(context: Context, behaviour: str) -> None:
    mac = desk(context)
    mac.font_hosts = {
        "refusing every request": "refusing",
        "leaving every request unanswered": "unanswered",
    }[behaviour]
    mac.open()


@when("ka-desk is quit and opened again")
@given("ka-desk is quit and opened again")
def ka_desk_is_reopened(context: Context) -> None:
    mac = desk(context)
    mac.quit()
    mac.open()


@given("ka-desk is quit")
@when("ka-desk is quit")
def ka_desk_is_quit(context: Context) -> None:
    desk(context).quit()


@given('ka-desk has been opened, has listed the folder "{name}" and has been quit')
def ka_desk_has_listed(context: Context, name: str) -> None:
    mac = desk(context)
    mac.open()
    on = page(context)
    wait_for_first_use(on)
    mac.answer_chooser_with(mac.folder(name))
    button(on, CHOOSE_INSTANCE).click()
    expect(button(on, REMOVE).first).to_be_visible(timeout=SCREEN_TIMEOUT_MS)
    expect(button(on, CHOOSE_INSTANCE)).to_have_count(0, timeout=SCREEN_TIMEOUT_MS)
    mac.quit()
    mac.settings_path = mac.the_settings_file()
    mac.settings_bytes = mac.settings_path.read_bytes()


@when('the owner presses "{label}" and chooses the folder "{name}"')
@given('the owner presses "{label}" and chooses the folder "{name}"')
def press_and_choose(context: Context, label: str, name: str) -> None:
    mac = desk(context)
    on = page(context)
    mac.answer_chooser_with(mac.folder(name))
    expect(button(on, label)).to_be_visible(timeout=SCREEN_TIMEOUT_MS)
    button(on, label).click()


@when('the owner presses "{label}" and cancels the folder chooser')
def press_and_cancel(context: Context, label: str) -> None:
    mac = desk(context)
    on = page(context)
    mac.answer_chooser_with(None)
    expect(button(on, label)).to_be_visible(timeout=SCREEN_TIMEOUT_MS)
    button(on, label).click()


@when('the owner presses "{label}"')
def press(context: Context, label: str) -> None:
    on = page(context)
    expect(button(on, label).first).to_be_visible(timeout=SCREEN_TIMEOUT_MS)
    context.buttons_before = button_names(on)
    button(on, label).first.click()


@when("the owner presses Escape")
def press_escape(context: Context) -> None:
    page(context).keyboard.press("Escape")


@when("the owner confirms the removal")
def confirm_removal(context: Context) -> None:
    on = page(context)
    choice = desk(context).removal_choice
    assert choice is not None, "No confirmation was seen to open."
    button(on, choice).last.click()


@when('uv is added to the folder on the login shell\'s PATH')
def uv_is_added(context: Context) -> None:
    mac = desk(context)
    mac.put_tools(mac.login_path_folder, ["uv"])


@given('the tool "{tool}" is taken off the login shell\'s PATH')
def tool_taken_off(context: Context, tool: str) -> None:
    mac = desk(context)
    (mac.login_path_folder / TOOL_PROGRAMS[tool]).unlink()


@when("uv is added to the folder on the PATH ka-desk was opened with")
def uv_is_added_to_start_path(context: Context) -> None:
    mac = desk(context)
    mac.put_tools(mac.start_path_folder, ["uv"])


@when("the owner activates KensaiApp's address")
def activate_address(context: Context) -> None:
    on = page(context)
    context.url_before = on.url
    on.get_by_role("link", name=KENSAIAPP_ADDRESS).first.click()


@when('the owner reaches "{label}" with Tab alone and presses {key}')
def tab_and_press(context: Context, label: str, key: str) -> None:
    on = page(context)
    expect(button(on, label).first).to_be_visible(timeout=SCREEN_TIMEOUT_MS)
    press_tab_until(on, label)
    context.buttons_before = button_names(on)
    on.keyboard.press(key)


@when("the owner reaches the choice that removes with Tab alone and presses Enter")
def tab_to_removal_and_enter(context: Context) -> None:
    on = page(context)
    choice = desk(context).removal_choice
    assert choice is not None, "No confirmation was seen to open."
    press_tab_until(on, choice, last=True)
    on.keyboard.press("Enter")


@when('the owner reaches "{label}" with Tab alone and the folder chooser answers "{name}"')
def tab_and_choose(context: Context, label: str, name: str) -> None:
    mac = desk(context)
    on = page(context)
    mac.answer_chooser_with(mac.folder(name))
    expect(button(on, label).first).to_be_visible(timeout=SCREEN_TIMEOUT_MS)
    press_tab_until(on, label)
    on.keyboard.press("Enter")


@when('the owner moves focus away from "{label}"')
def move_focus_away(context: Context, label: str) -> None:
    on = page(context)
    on.keyboard.press("Tab")


# --- the settings file


@given("the settings file is replaced by bytes that are not a setting")
@when("the settings file is replaced by bytes that are not a setting")
def settings_damaged(context: Context) -> None:
    mac = desk(context)
    assert mac.settings_path is not None
    mac.settings_bytes = (
        b"this is not ka-desk's setting {\n\x00\xff" + str(time.monotonic_ns()).encode()
    )
    mac.settings_path.write_bytes(mac.settings_bytes)


@given("the folder that holds the settings file cannot be written to")
def settings_folder_read_only(context: Context) -> None:
    mac = desk(context)
    assert mac.settings_path is not None
    mac.make_read_only(mac.settings_path.parent)


@given("the settings file is deleted")
@when("the settings file is deleted")
def settings_deleted(context: Context) -> None:
    mac = desk(context)
    assert mac.settings_path is not None
    mac.settings_path.unlink()


# ---------------------------------------------------------------------------------------------
# Then — what is seen


@then("the body is the first-use screen")
def body_is_first_use(context: Context) -> None:
    wait_for_first_use(page(context))


@then("the body is the first-use screen, once the login shell has run past its limit")
def body_is_first_use_after_limit(context: Context) -> None:
    wait_for_first_use(page(context), timeout=LONG_TIMEOUT_MS)


@then("the body is the missing-tools screen, once the login shell has run past its limit")
def body_is_missing_tools_after_limit(context: Context) -> None:
    wait_for_missing_tools(page(context), timeout=LONG_TIMEOUT_MS)


@then("the body is the missing-tools screen")
def body_is_missing_tools(context: Context) -> None:
    wait_for_missing_tools(page(context))


@then('the body is the core-choosing screen for "{name}"')
def body_is_core_choosing(context: Context, name: str) -> None:
    wait_for_core_choosing(page(context), name)


@then('the body is the project list, showing "{name}" by its folder\'s name and full path')
def body_is_project_list(context: Context, name: str) -> None:
    on = page(context)
    wait_for_project_list(on)
    text = body_text(on)
    folder = desk(context).folder(name)
    assert name in text, f"The folder's name {name!r} is not shown: {text!r}"
    assert str(folder) in text, f"The folder's full path {str(folder)!r} is not shown: {text!r}"


@then('"{name}" is marked "Missing" in words, and offers "Remove from the list"')
def marked_missing(context: Context, name: str) -> None:
    on = page(context)
    wait_for_project_list(on)
    text = body_text(on)
    assert name in text, text
    assert re.search(r"\bMissing\b", text), f'"Missing" is not shown in words: {text!r}'


@then(
    "the body says ka-desk is checking for the tools, and offers no first-use, core-choosing or "
    "project-list control"
)
def body_is_checking(context: Context) -> None:
    on = page(context)
    deadline = time.monotonic() + 30
    while time.monotonic() < deadline and not on.title().strip():
        time.sleep(0.1)
    assert on.title().strip(), "The window has no title while ka-desk checks for the tools."
    main_text = body_text(on).strip()
    assert main_text, "The body says nothing while ka-desk checks for the tools."
    for label in (CHOOSE_INSTANCE, CHOOSE_CORE, REMOVE, CHECK_AGAIN):
        expect(button(on, label)).to_have_count(0)


@then('the missing-tools screen names "{tool}" alone')
def names_alone(context: Context, tool: str) -> None:
    on = page(context)
    wait_for_missing_tools(on)
    text = body_text(on)
    assert named(text, tool), f"{tool!r} is not named: {text!r}"
    for other in TOOLS:
        if other != tool:
            assert not named(text, other), f"{other!r} is named, and it is on the Mac: {text!r}"


@then('the missing-tools screen names "{first}" and "{second}" and not "{third}"')
def names_two(context: Context, first: str, second: str, third: str) -> None:
    on = page(context)
    wait_for_missing_tools(on)
    text = body_text(on)
    assert named(text, first), text
    assert named(text, second), text
    assert not named(text, third), text


@then("no tool on the list is named as missing")
def none_named(context: Context) -> None:
    on = page(context)
    wait_for_first_use(on)
    text = body_text(on)
    for tool in TOOLS:
        assert not named(text, tool), f"{tool!r} is named: {text!r}"


@then("the screen offers no move and no answer, only \"Check again\" and copying")
def no_move_no_answer(context: Context) -> None:
    on = page(context)
    for role in ("textbox", "searchbox", "combobox", "spinbutton"):
        expect(on.get_by_role(role)).to_have_count(0)
    others = [
        name for name in button_names(on) if name != CHECK_AGAIN and "copy" not in name.lower()
    ]
    assert not others, f"The screen offers controls beyond Check again and copying: {others}"


@then("the screen shows KensaiApp's address in full, as a link, with a control that copies it")
def shows_address(context: Context) -> None:
    on = page(context)
    link = on.get_by_role("link", name=KENSAIAPP_ADDRESS).first
    expect(link).to_be_visible(timeout=SCREEN_TIMEOUT_MS)
    expect(link).to_contain_text(KENSAIAPP_ADDRESS)
    copies = [name for name in button_names(on) if "copy" in name.lower()]
    assert copies, "No control beside the address copies it."


@then("the header names \"KensaiApp\", and the screen shows no project state word")
def header_and_no_state_word(context: Context) -> None:
    on = page(context)
    expect(on.get_by_role("banner").first).to_contain_text("KensaiApp")
    text = body_text(on)
    title = on.title()
    for word in PROJECT_STATE_WORDS:
        assert word not in text, f"The screen shows {word!r}."
        assert word not in title, f"The window's title shows {word!r}."


@then("the screen shows no notice")
def no_notice(context: Context) -> None:
    on = page(context)
    expect(button(on, COPY_PATH)).to_have_count(0)
    assert str(desk(context).settings_base) not in body_text(on)


@then("none of the tools on the PATH was run")
def no_tool_run(context: Context) -> None:
    ran = desk(context).tools_run()
    assert not ran, f"ka-desk ran {ran}."


@then("the login shell was run once")
def shell_ran_once(context: Context) -> None:
    runs = desk(context).login_shell_runs()
    assert runs == 1, f"The login shell was run {runs} times."


@then("the token the shell files export is nowhere on the screen")
def no_shell_token(context: Context) -> None:
    assert SHELL_TOKEN not in body_text(page(context))


@then("the token in the .env is nowhere on the screen and nowhere in the settings file")
def no_env_token(context: Context) -> None:
    mac = desk(context)
    assert ENV_TOKEN not in body_text(page(context))
    for path in mac.settings_files():
        assert ENV_TOKEN.encode() not in path.read_bytes(), f"{path} holds the token."
        assert SHELL_TOKEN.encode() not in path.read_bytes(), f"{path} holds the shell's token."


@then('focus is on "{label}"')
def focus_is_on(context: Context, label: str) -> None:
    expect(button(page(context), label).first).to_be_focused(timeout=SCREEN_TIMEOUT_MS)


@then("focus is on a control of the new body")
def focus_on_a_control(context: Context) -> None:
    on = page(context)
    deadline = time.monotonic() + 10
    tag = None
    while time.monotonic() < deadline:
        tag = on.evaluate(
            "() => document.activeElement && document.activeElement !== document.body"
            " ? (document.activeElement.getAttribute('role') || document.activeElement.tagName)"
            " : null"
        )
        # A text field is a control too: the project list puts focus in its "Project name" field.
        if tag is not None and tag.lower() in ("button", "a", "link", "input", "textbox"):
            return
        time.sleep(0.1)
    raise AssertionError(f"Focus is not on a control of the new body, but on {tag!r}.")


@then("no settings file is kept")
def no_settings_file(context: Context) -> None:
    files = desk(context).settings_files()
    assert not files, f"A settings file is kept: {files}"


@then('the settings file holds the path of "{name}"')
def settings_holds(context: Context, name: str) -> None:
    mac = desk(context)
    path = mac.the_settings_file()
    assert str(mac.folder(name)).encode() in path.read_bytes(), path.read_text(errors="replace")


@then('the settings file does not hold the path of "{name}"')
def settings_does_not_hold(context: Context, name: str) -> None:
    mac = desk(context)
    for path in mac.settings_files():
        assert str(mac.folder(name)).encode() not in path.read_bytes(), path.read_text(
            errors="replace"
        )


@then('the settings file does not hold the path of the core/ folder of "{name}"')
def settings_does_not_hold_found_core(context: Context, name: str) -> None:
    mac = desk(context)
    found = str(mac.folder(name) / "core").encode()
    for path in mac.settings_files():
        assert found not in path.read_bytes(), path.read_text(errors="replace")


@then("the settings file is byte for byte as it was")
def settings_unchanged(context: Context) -> None:
    mac = desk(context)
    assert mac.settings_path is not None and mac.settings_bytes is not None
    assert mac.settings_path.read_bytes() == mac.settings_bytes, "The settings file changed."


@then('the folders "{first}" and "{second}" are byte for byte as they were')
@then('the folder "{first}" is byte for byte as it was')
def folders_unchanged(context: Context, first: str, second: str | None = None) -> None:
    mac = desk(context)
    for name in (first, second):
        if name is not None:
            assert snapshot(mac.folder(name)) == mac.folder_snapshots[name], (
                f'Something in the folder "{name}" changed.'
            )


@then("a confirmation opens in place, with focus on the choice that keeps the instance")
def confirmation_opens(context: Context) -> None:
    on = page(context)
    before = list(getattr(context, "buttons_before", []))
    keep = None
    deadline = time.monotonic() + 10
    while time.monotonic() < deadline:
        keep = focused_button_name(on)
        if keep and keep != REMOVE:
            break
        time.sleep(0.1)
    assert keep and keep != REMOVE, (
        f"Focus is not on a choice that keeps the instance, but on {keep!r}."
    )
    after = button_names(on)
    new = list(after)
    for name in before:
        if name in new:
            new.remove(name)
    if keep in new:
        new.remove(keep)
    candidates = sorted(set(new))
    if not candidates and REMOVE in after:
        # The choice that removes carries the same label as the control that opened it.
        candidates = [REMOVE]
    assert len(candidates) == 1, (
        f"The confirmation's choice that removes cannot be told apart: before {before}, "
        f"after {after}, focus on {keep!r}."
    )
    desk(context).removal_choice = candidates[0]


@then("the instance's \"Remove from the list\" and both choices of its confirmation use no waiting colour")
@then("no waiting colour is used on the screen")
def no_waiting(context: Context) -> None:
    no_waiting_colour(page(context))


@then("the help service was handed exactly KensaiApp's address, and nothing else")
def help_was_handed(context: Context) -> None:
    mac = desk(context)
    deadline = time.monotonic() + 10
    while time.monotonic() < deadline and not mac.help_addresses():
        time.sleep(0.1)
    assert mac.help_addresses() == [KENSAIAPP_ADDRESS], mac.help_addresses()


@then("the page has not left ka-desk")
def page_stayed(context: Context) -> None:
    on = page(context)
    assert on.url == context.url_before, f"The page went to {on.url}."
    expect(button(on, CHOOSE_INSTANCE)).to_be_visible()


@then('the screen shows the characters "{characters}" and they add no element to the page')
def characters_as_text(context: Context, characters: str) -> None:
    on = page(context)
    expect(on.locator("body")).to_contain_text(characters, timeout=SCREEN_TIMEOUT_MS)
    assert on.locator('img[src="x"]').count() == 0, "The folder's name added an image element."
    assert on.locator("[onerror]").count() == 0, "The folder's name added an element."
    assert not desk(context).dialogs, f"A dialog opened: {desk(context).dialogs}"


@then("the window's title is noted as the title of {screen}")
def note_title(context: Context, screen: str) -> None:
    on = page(context)
    title = on.title()
    for word in PROJECT_STATE_WORDS:
        assert word not in title, f"The title of {screen} shows {word!r}: {title!r}"
    desk(context).titles[screen] = title


@then("the {count:d} titles noted are all different")
def titles_differ(context: Context, count: int) -> None:
    titles = desk(context).titles
    assert len(titles) == count, titles
    assert len(set(titles.values())) == count, f"Two screens share a title: {titles}"


@then("the notice shows the path the unreadable file was set aside to, with \"Copy path\"")
def notice_shows_set_aside(context: Context) -> None:
    mac = desk(context)
    on = page(context)
    expect(button(on, COPY_PATH).first).to_be_visible(timeout=SCREEN_TIMEOUT_MS)
    assert mac.settings_path is not None and mac.settings_bytes is not None
    holding = [
        path
        for path in mac.settings_files()
        if path.read_bytes() == mac.settings_bytes and path not in mac.set_aside_paths
    ]
    assert len(holding) == 1, (
        f"No one new file beside the setting holds the unreadable bytes: {mac.settings_files()}"
    )
    set_aside = holding[0]
    assert set_aside != mac.settings_path, "The unreadable file was not moved."
    assert set_aside.parent == mac.settings_path.parent, "The file was not set aside beside it."
    expect(on.locator("body")).to_contain_text(str(set_aside))
    mac.set_aside_paths.append(set_aside)
    context.earlier_set_aside = dict(getattr(context, "earlier_set_aside", {}))
    context.earlier_set_aside[set_aside] = set_aside.read_bytes()


@then("the file set aside before is byte for byte as it was")
def earlier_unchanged(context: Context) -> None:
    for path, content in context.earlier_set_aside.items():
        assert path.read_bytes() == content, f"{path} changed."


@then("the notice shows the settings file's own path, with \"Copy path\"")
def notice_shows_own_path(context: Context) -> None:
    mac = desk(context)
    on = page(context)
    expect(button(on, COPY_PATH).first).to_be_visible(timeout=SCREEN_TIMEOUT_MS)
    assert mac.settings_path is not None
    expect(on.locator("body")).to_contain_text(str(mac.settings_path))


@then("the notice has left")
def notice_left(context: Context) -> None:
    mac = desk(context)
    on = page(context)
    for path in mac.set_aside_paths:
        expect(on.locator("body")).not_to_contain_text(str(path), timeout=SCREEN_TIMEOUT_MS)


@then('"Copy path" reads "Copied"')
def reads_copied(context: Context) -> None:
    expect(button(page(context), COPIED).first).to_be_visible(timeout=SCREEN_TIMEOUT_MS)


@then('the control reads "Copy path" again')
def reads_copy_path_again(context: Context) -> None:
    on = page(context)
    expect(button(on, COPIED)).to_have_count(0, timeout=SCREEN_TIMEOUT_MS)
    expect(button(on, COPY_PATH).first).to_be_visible()


@then("every request the page made went to ka-desk's loopback address or to the two font hosts")
def requests_are_local_or_fonts(context: Context) -> None:
    others = []
    for url in desk(context).requests:
        match = re.match(r"^[a-z]+://([^/:]+|\[[^\]]+\])", url)
        if url.startswith(("data:", "blob:", "about:")):
            continue
        host = match.group(1) if match else url
        if host not in LOOPBACK_HOSTS and host not in FONT_HOSTS:
            others.append(url)
    assert not others, f"The page reached beyond the font hosts: {others}"


@then("no animation is running")
def nothing_moves(context: Context) -> None:
    no_running_animation(page(context))


@then("every control on the screen is at least 44 by 44 CSS pixels")
def targets(context: Context) -> None:
    targets_at_least_44(page(context))


@then("the screen does not scroll horizontally")
def no_horizontal(context: Context) -> None:
    no_horizontal_scroll(page(context))
