"""One-time cleanup: delete the old summary PDFs from a data folder.

Older versions wrote summary PDFs into the date folder:
- a batch's summary, `{batch} Summary.pdf`, which the batch record in day.toml names in `summary_pdf_path`;
- a batch's summary of one account, `{batch} Summary - {account}.pdf`;
- the day summary, `Day Summary.pdf`, and of one account, `Day Summary - {account}.pdf`.
The app no longer writes any of them into the data folder.

Usage: python tools/delete-summary-pdfs.py <data folder> [--delete]

Without --delete it only lists what it would delete. A file is deleted only when it lies directly in its
date folder and a batch record names it or its name is one of the names above (any case).
day.toml is never changed.
"""

import re
import sys
import tomllib
from pathlib import Path

USAGE = "Usage: python tools/delete-summary-pdfs.py <data folder> [--delete]"
DATE_FOLDER = re.compile(r"^\d{4}-\d{2}-\d{2}$")
# The names no record keeps: a batch's summary of one account, and the day summary.
UNRECORDED_SUMMARY = re.compile(r"^(\d+ summary - .+|day summary( - .+)?)\.pdf$", re.IGNORECASE)


def format_size(size: int) -> str:
    value = float(size)
    for unit in ("B", "KB", "MB", "GB"):
        if value < 1024 or unit == "GB":
            if unit == "B":
                return f"{size} B"
            return f"{value:.1f} {unit}" if value < 10 else f"{value:.0f} {unit}"
        value /= 1024
    raise AssertionError("unreachable")


def is_plain_name(name: str) -> bool:
    return bool(name) and not any(bad in name for bad in ("/", "\\", ".."))


def summary_names(day_toml: Path) -> list[str]:
    with day_toml.open("rb") as file:
        record = tomllib.load(file)
    names: list[str] = []
    for batch in record.get("label_batches", []):
        name = batch.get("summary_pdf_path")
        if isinstance(name, str) and is_plain_name(name) and name not in names:
            names.append(name)
    return names


def unrecorded_summaries(date_folder: Path) -> list[Path]:
    return sorted(
        file for file in date_folder.iterdir() if file.is_file() and UNRECORDED_SUMMARY.match(file.name)
    )


def candidates_of(date_folder: Path) -> list[Path]:
    day_toml = date_folder / "day.toml"
    if not day_toml.is_file():
        print(f"{date_folder.name}: no day.toml, skipped")
        return []
    try:
        names = summary_names(day_toml)
    except (tomllib.TOMLDecodeError, OSError, UnicodeDecodeError, AttributeError) as error:
        print(f"{date_folder.name}: day.toml cannot be read ({error}), skipped")
        return []
    recorded = [date_folder / name for name in names if (date_folder / name).is_file()]
    return recorded + [file for file in unrecorded_summaries(date_folder) if file not in recorded]


def main(argv: list[str]) -> int:
    if not argv or "--help" in argv or "-h" in argv:
        print(USAGE)
        return 0
    delete = "--delete" in argv
    paths = [arg for arg in argv if arg != "--delete"]
    if len(paths) != 1:
        print(USAGE)
        return 1
    data_folder = Path(paths[0])
    if not data_folder.is_dir():
        print(f"The data folder does not exist: {data_folder}")
        return 1

    print("Close Packing before running with --delete.")
    found: list[Path] = []
    dates = 0
    for date_folder in sorted(data_folder.iterdir()):
        if not date_folder.is_dir() or not DATE_FOLDER.match(date_folder.name):
            continue
        files = candidates_of(date_folder)
        if not files:
            continue
        dates += 1
        found.extend(files)
        size = sum(file.stat().st_size for file in files)
        print(f"{date_folder.name}: {', '.join(file.name for file in files)} ({format_size(size)})")

    total = format_size(sum(file.stat().st_size for file in found))
    if not delete:
        print(
            f"{len(found)} summary PDFs in {dates} dates, {total}. "
            "Nothing deleted: run again with --delete to delete them."
        )
        return 0

    deleted_size = 0
    deleted = 0
    failed: list[str] = []
    for file in found:
        size = file.stat().st_size
        try:
            file.unlink()
        except OSError as error:
            failed.append(f"{file.parent.name}/{file.name} ({error.strerror or error})")
            continue
        deleted += 1
        deleted_size += size
    print(f"Deleted {deleted} summary PDFs ({format_size(deleted_size)}).")
    if failed:
        print("Not deleted: " + "; ".join(failed))
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
