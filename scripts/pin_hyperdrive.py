"""Pin the Windows and Linux packages in addons.json from a verified rclone release.

Download the amd64 and arm64 ZIPs for both systems and SHA256SUMS from downloads.rclone.org/vVERSION/
and verify the signature on SHA256SUMS with rclone's signing key before running.
"""

import argparse
import hashlib
import json
from pathlib import Path
import re
from zipfile import ZipFile


def packages(version, directory):
    if not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+", version):
        raise ValueError("Expected a release number such as 1.76.1")
    sums = (directory / "SHA256SUMS").read_text(encoding="utf-8").splitlines()
    files = {}
    for arch, system, cpu in (
        ("x64", "windows", "amd64"), ("arm64", "windows", "arm64"),
        ("linux-x64", "linux", "amd64"), ("linux-arm64", "linux", "arm64"),
    ):
        folder = f"rclone-v{version}-{system}-{cpu}"
        program = "rclone.exe" if system == "windows" else "rclone"
        archive = directory / f"{folder}.zip"
        expected = [fields[0].lower() for line in sums
                    if len(fields := line.split()) == 2 and fields[1].removeprefix("*") == archive.name]
        with archive.open("rb") as stream:
            digest = hashlib.file_digest(stream, "sha256").hexdigest()
            if expected != [digest]:
                raise ValueError(f"Missing, duplicate or incorrect SHA-256 for {archive.name}")
            with ZipFile(stream) as package:
                if not package.getinfo(f"{folder}/{program}").file_size:
                    raise ValueError(f"Empty executable in {archive.name}")
        files[arch] = {
            "url": f"https://downloads.rclone.org/v{version}/{archive.name}",
            "sha256": digest,
            "size": archive.stat().st_size,
        }
    return files


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("version")
    parser.add_argument("directory", type=Path)
    args = parser.parse_args()
    manifest = Path(__file__).resolve().parents[1] / "addons.json"
    data = json.loads(manifest.read_bytes())
    addon, = (item for item in data["addons"] if item["id"] == "hyperdrive")
    addon.update(version=args.version, files=packages(args.version, args.directory))
    manifest.write_text(json.dumps(data, ensure_ascii=False, indent=2) + "\n", encoding="utf-8", newline="\n")


if __name__ == "__main__":
    main()
