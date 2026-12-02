"""Exercise default shortcuts in unmodified public Windows x64 Codex releases."""

import os
from pathlib import Path

from desktop import layouts
from matrix import Comparison, composer, placeholder, us


def exercise(version, layout):
    session = Comparison(version, layout)
    try:
        session.draft(placeholder, 30)
        session.window.switch(layout)
        draft = session.regular_text()
        if not session.transition(
            "Ctrl+C · draft", "ctrl+c",
            lambda text: composer(text) == placeholder,
            lambda text: composer(text) == draft,
            "Cleared draft", f"Retained {draft}",
        ):
            session.clear()
            print("  Ctrl+C cleared that draft after switching to US")
        session.turn()
        session.quit()
        return session.results
    except Exception:
        print("Last terminal view", session.screen.read())
        raise
    finally:
        session.screen.close()
        session.window.close()
        session.server.stop.set()
        session.server.shutdown()


def main():
    version = os.environ["CODEX_VERSION"]
    names = layouts()
    summary = Path(os.environ["GITHUB_STEP_SUMMARY"])
    checks = ["Ctrl+C · draft", "Ctrl+C · held turn", "Ctrl+D · empty"]
    with summary.open("w", encoding="utf-8") as out:
        print(f"### Windows x64 {version}", file=out)
        print(f"Codex `{os.environ['CODEX_SOURCE']}` · Crossterm `{os.environ['CROSSTERM_PIN']}`", file=out)
        print(f"\nOfficial release ZIP SHA-256 `{os.environ['ARCHIVE_SHA256']}`", file=out)
        print("\nWindows Terminal 1.24.12741.0 with its default keybindings. "
              "Scan codes from SendInput, foreground layout verified per chord. "
              "Interruptions were checked against UI Automation, a held loopback stream "
              "and the saved turn_aborted reason.\n", file=out)
        print("| Layout | ID | Draft | " + " | ".join(checks) + " |", file=out)
        print("|---|---|---|---|---|---|", file=out)
        for layout in [us, "00000419", "00020419", "0000042b", "0002042b"]:
            print(f"Layout {names[layout]} ({layout})")
            results = exercise(version, layout)
            draft = results[(layout, "Text (D, Shift+D, C, Shift+C)")][1]
            outcomes = [results[(layout, name)] for name in checks]
            values = " | ".join(outcome for _, outcome in outcomes)
            print(f"| {names[layout]} | `{layout}` | {draft} | {values} |", file=out)
            expected = version != "0.173.0" or layout == us
            assert all(ok == expected for ok, outcome in outcomes), (layout, outcomes)
    print(f"Verified 15 Ctrl+C/D outcomes for {version}")


if __name__ == "__main__":
    main()
