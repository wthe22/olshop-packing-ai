"""The v0.8.0-beta.5 migration (D-APP-45): each date of a data folder goes from its journal to the three files
that are the date's truth from v0.8.0-beta.5 on, `day.toml`, `orders.csv` and `order-contents.toml`.

    python migrate-journal.py convert "D:\\Packing\\packing-data" [--dry-run]
    python migrate-journal.py revert  "D:\\Packing\\packing-data" [--dry-run]
    python migrate-journal.py delete  "D:\\Packing\\packing-data" [--dry-run]

The journal-era app already writes the three files as views of the journal, sealed: `day.toml` holds the
SHA-256 of the other two, the journal `seq` it was written at, and on its last line the SHA-256 of its own
text. `convert` takes a date only when all of that checks out, as the app checks it, so the views say what
the journal says. Then `orders.csv` and `order-contents.toml` stay as they are, and `day.toml` changes
only where v0.8.0-beta.5 differs: no `journal_seq`; each label group's *Sent* mark becomes `press_print_time`, the
time of its last `print_sent` in the journal, and *Printed* becomes `is_printed`; schema 3.0; a new seal.
The new `day.toml` is read back and compared with the old one key by key before it is kept.

The journal moves, and a copy of the old `day.toml` goes, into the date's `update v0.8.0-beta.5\\` folder with an
`update.toml` list, the backup of an Update (D-APP-36). `revert` puts the journal and the old `day.toml`
back; a date whose `day.toml` changed after the migration (a batch saved by v0.8.0-beta.5) is left as it is and
named. `delete` removes the `update v0.8.0-beta.5\\` folders once the dates look right; there is no way back.
Both are `update-backup.py`'s, beside this script.

A date that does not check out is left as it is and named, with why: open it once in Packing v0.8 so the
app writes its views again, then run the script again. `--dry-run` lists what would happen and changes
nothing. Started with nothing (a double-click), the script asks for the folder and the command.

Close every copy of Packing that uses the data folder first. Needs Python 3.11 or later.
"""

import hashlib
import importlib.util
import json
import re
import shutil
import sys
from pathlib import Path

try:
    import tomllib
except ImportError:
    print("This script needs Python 3.11 or later.")
    sys.exit(2)

VERSION = "0.8.0-beta.5"
UPDATE = f"update v{VERSION}"
DATE_FOLDER = re.compile(r"^\d{4}-\d{2}-\d{2}$")
JOURNAL = "journal.jsonl"
DAY = "day.toml"
ORDERS = "orders.csv"
CONTENTS = "order-contents.toml"
SEAL = "# sha256: "
OLD_SCHEMA = "2.1"
NEW_SCHEMA = "3.0"


class Refused(Exception):
    """Why a date is left as it is."""


def sha256_of(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def unsealed(text: str, name: str) -> str:
    """The text before the seal line, once the seal matches it."""
    body, _, last = text.rstrip("\n").rpartition("\n")
    if not last.startswith(SEAL):
        raise Refused(f"{name} has no seal line")
    body += "\n"
    if sha256_of(body.encode("utf-8")) != last[len(SEAL) :].strip():
        raise Refused(f"{name} was changed by hand since the app wrote it")
    return body


def sealed(body: str) -> str:
    return f"{body}{SEAL}{sha256_of(body.encode('utf-8'))}\n"


def journal_records(path: Path) -> list:
    """The records of the journal, in order; each line is a seal, a space and the record's JSON."""
    records = []
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), start=1):
        if not line.strip():
            continue
        _, _, text = line.partition(" ")
        try:
            records.append(json.loads(text))
        except json.JSONDecodeError:
            raise Refused(f"{JOURNAL} line {number} is not a record") from None
    if not records:
        raise Refused(f"{JOURNAL} is empty")
    return records


def press_times(records: list) -> dict:
    """The time of each label group's last `print_sent` since its batch was last saved, by (batch,
    group); a mark taken back takes its time away."""
    times = {}
    for record in records:
        kind = record.get("type")
        if kind in ("batch_saved", "batch_reverted"):
            batch = record["batch"]
            times = {key: time for key, time in times.items() if key[0] != batch}
        elif kind == "print_sent":
            key = (record["batch"], record["group"])
            if record["sent"]:
                times[key] = record["time"]
            else:
                times.pop(key, None)
    return times


def checked(date_dir: Path) -> tuple:
    """The old `day.toml` text and its body, once the date's views check out against its journal."""
    for name in (JOURNAL, DAY, ORDERS, CONTENTS):
        if not (date_dir / name).is_file():
            raise Refused(f"no {name}")
    if (date_dir / ".partial").exists():
        raise Refused("a change was cut short (.partial); open the date in Packing first")
    text = (date_dir / DAY).read_text(encoding="utf-8")
    body = unsealed(text, DAY)
    day = tomllib.loads(body)
    if day.get("schema") != OLD_SCHEMA:
        raise Refused(f"{DAY} is schema {day.get('schema')}, not {OLD_SCHEMA}")
    for name, key in ((ORDERS, "orders_csv_sha256"), (CONTENTS, "order_contents_sha256")):
        if sha256_of((date_dir / name).read_bytes()) != day.get(key):
            raise Refused(f"{name} was changed by hand since the app wrote it")
    header = (date_dir / ORDERS).read_text(encoding="utf-8").split("\n", 1)[0]
    if not header.rstrip("\r").endswith(f",schema:{OLD_SCHEMA}"):
        raise Refused(f"{ORDERS} is not schema {OLD_SCHEMA}")
    records = journal_records(date_dir / JOURNAL)
    if day.get("journal_seq") != records[-1].get("seq"):
        raise Refused(f"{DAY} is older than the journal")
    return body, day, records


def converted(body: str, day: dict, records: list) -> str:
    """The v0.8.0-beta.5 `day.toml` body: line by line, so every other line stays as the app wrote it."""
    times = press_times(records)
    groups = [(batch["id"], group) for batch in day.get("label_batches", []) for group in batch["result_groups"]]
    at = -1
    lines = []
    for line in body.splitlines():
        if line.startswith("journal_seq = "):
            continue
        if line == f'schema = "{OLD_SCHEMA}"':
            line = f'schema = "{NEW_SCHEMA}"'
        elif line.startswith("is_marked_as_sent = "):
            at += 1
            batch, group = groups[at]
            if group["is_marked_as_sent"]:
                time = times.get((batch, group["code"]))
                if time is None:
                    raise Refused(f"group {batch}-{group['code']} is marked Sent, but the journal has no print_sent")
                line = f'press_print_time = "{time}"'
            else:
                continue
        elif line.startswith("is_marked_as_printed = "):
            line = line.replace("is_marked_as_printed", "is_printed", 1)
        lines.append(line)
    if at + 1 != len(groups):
        raise Refused(f"{DAY} names its groups in an unexpected way")
    return "\n".join(lines) + "\n"


def same_but_marks(old: dict, new: dict, times: dict):
    """The new `day.toml` equals the old one but for the keys the migration changes."""
    expected = json.loads(json.dumps(old))
    expected["schema"] = NEW_SCHEMA
    del expected["journal_seq"]
    for batch in expected.get("label_batches", []):
        for group in batch["result_groups"]:
            if group.pop("is_marked_as_sent"):
                group["press_print_time"] = times[(batch["id"], group["code"])]
            group["is_printed"] = group.pop("is_marked_as_printed")
    if expected != new:
        raise Refused(f"the new {DAY} does not read back as the old one; nothing was changed")


def log_text(old_sha: str, new_sha: str) -> str:
    """The `update.toml` that `update-backup.py` reads: the journal moved, the old day.toml kept."""
    return (
        f'version = "{VERSION}"\n'
        f'day_after = "{new_sha}"\n\n'
        f'[[step]]\nkind = "moved"\nfrom = "{JOURNAL}"\nto = "{UPDATE}/{JOURNAL}"\n\n'
        f'[[step]]\nkind = "kept"\nfile = "{DAY}"\nsha256 = "{old_sha}"\n'
    )


def convert_date(date_dir: Path, dry_run: bool):
    body, day, records = checked(date_dir)
    new_body = converted(body, day, records)
    same_but_marks(day, tomllib.loads(new_body), press_times(records))
    if (date_dir / UPDATE).exists():
        raise Refused(f"{UPDATE} is there already")
    print(f"  move {JOURNAL} and a copy of {DAY} into {UPDATE}, write {DAY} for v0.8.0-beta.5")
    if dry_run:
        return
    old = (date_dir / DAY).read_bytes()
    new = sealed(new_body).encode("utf-8")
    update = date_dir / UPDATE
    update.mkdir()
    (update / DAY).write_bytes(old)
    (update / "update.toml").write_text(log_text(sha256_of(old), sha256_of(new)), encoding="utf-8")
    partial = date_dir / f"{DAY}.new"
    partial.write_bytes(new)
    (date_dir / JOURNAL).rename(update / JOURNAL)
    partial.replace(date_dir / DAY)


def convert(data_dir: Path, dry_run: bool) -> int:
    done, left = 0, []
    for date_dir in sorted(p for p in data_dir.iterdir() if p.is_dir() and DATE_FOLDER.match(p.name)):
        if not (date_dir / JOURNAL).is_file():
            continue
        print(date_dir.name)
        try:
            convert_date(date_dir, dry_run)
            done += 1
        except Refused as why:
            left.append((date_dir.name, str(why)))
        except OSError as error:
            left.append((date_dir.name, str(error)))
    would = "would be " if dry_run else ""
    print(f"\n{done} date(s) {would}converted.")
    if left:
        print(f"{len(left)} date(s) left as they are:")
        for name, why in left:
            print(f"  {name}: {why}")
        return 1
    return 0


def update_backup():
    path = Path(__file__).with_name("update-backup.py")
    spec = importlib.util.spec_from_file_location("update_backup", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def main(argv) -> int:
    words = [arg for arg in argv if arg != "--dry-run"]
    dry_run = "--dry-run" in argv
    asked = not words
    if asked:
        data_dir = Path(input("Data folder: ").strip().strip('"'))
        answer = input("Convert, revert or delete the backup? (c/r/d): ").strip().lower()[:1]
        command = {"c": "convert", "r": "revert", "d": "delete"}.get(answer, "")
    else:
        command = words[0]
        data_dir = Path(words[1]) if len(words) > 1 else Path()
    if command not in ("convert", "revert", "delete") or (not asked and len(words) != 2):
        print('Usage: python migrate-journal.py convert|revert|delete "<data folder>" [--dry-run]')
        code = 2
    elif not data_dir.is_dir():
        print(f"{data_dir} is not a folder.")
        code = 2
    elif command == "convert":
        code = convert(data_dir, dry_run)
    else:
        code = update_backup().work(command, data_dir, f"v{VERSION}", asked, dry_run)
    if asked:
        input("\nPress Enter to close.")
    return code


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
