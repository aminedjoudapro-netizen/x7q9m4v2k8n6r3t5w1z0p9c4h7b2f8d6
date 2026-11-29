"""Check the SystemWorks NSIS recipe and its notice inventory offline."""

import argparse
import hashlib
import json
import re
import stat
import sys
import tomllib
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZIP_STORED, BadZipFile, ZipFile
from zlib import error as ZipCompressionError


CLIENT_FILES = ("target/release/SystemWorks.exe", "target/release/sw-report.exe")
NOTICE_FILES = ("THIRD_PARTY_NOTICES.md", "THIRD_PARTY_LICENSES.zip", "docs/SBOM.cdx.json")
EXPECTED_PAYLOAD = {name.casefold(): name for name in (*CLIENT_FILES, *NOTICE_FILES)}
BUILTIN_INCLUDES = {"logiclib.nsh", "filefunc.nsh"}
NSIS_COMMANDS = set("""
    Abort Call ClearErrors CreateDirectory CreateShortcut Delete DeleteRegKey FileClose
    FileOpen FileRead FileWrite Goto IfErrors IfFileExists InstallDir IntCmp IntOp Name
    OutFile Page Pop ReadRegStr RequestExecutionLevel RMDir SetCompressor SetErrorLevel
    SetShellVarContext StrCmp StrCpy System::Call Unicode UninstPage
    UserInfo::GetAccountType WriteRegStr
""".casefold().split())
UNSAFE_PATH = re.compile(r'[\x00-\x1f<>:"|?*$\[\]]')
NOTICE_NAME = re.compile(r"license|copying|notice|copyright", re.IGNORECASE)
NOTICE_SUFFIXES = {"", ".0", ".bsd-3-clause", ".md", ".mit", ".spdx", ".txt"}
PRIVATE_KEY = re.compile(rb"(?m)^\s*-----BEGIN [A-Z0-9 ]*PRIVATE KEY-----")
SHA256 = re.compile(r"[0-9a-f]{64}")
MAX_ZIP_SIZE = 32 * 1024 * 1024
MAX_ZIP_ENTRIES = 4096
MAX_MEMBER_SIZE = 8 * 1024 * 1024
MAX_TOTAL_MEMBER_SIZE = 64 * 1024 * 1024


def literal_argument(arguments):
    match = re.fullmatch(
        r"""(?:"([^"]*)"|'([^']*)'|`([^`]*)`|([^\s;#'"`]+))\s*(?:[;#].*)?""",
        arguments,
    )
    if not match:
        raise ValueError("expected one literal argument without switches")
    return next(value for value in match.groups() if value is not None)


def clean_segment(part):
    return (
        bool(part) and part not in {".", ".."} and not UNSAFE_PATH.search(part)
        and not part.endswith((" ", "."))
    )


def payload_path(value):
    parts = [part for part in value.replace("\\", "/").split("/") if part != "."]
    if len(parts) < 2 or parts[0] != ".." or not all(map(clean_segment, parts[1:])):
        raise ValueError("expected a literal path from packaging to a file inside the repository")
    return "/".join(parts[1:])


def check_recipe(root, source):
    payload = set()
    includes = set()
    in_location_macro = False
    in_section = False
    output_path_set = False
    uninstaller = False
    for line_number, text in enumerate(source.splitlines(), 1):
        line = text.strip()
        try:
            if line.endswith("\\") or "/*" in line or "*/" in line:
                raise ValueError("line continuations and block comments require recipe review")
            if not line or line.startswith((";", "#")):
                continue
            command, *tail = line.split(maxsplit=1)
            command = command.casefold()
            arguments = tail[0] if tail else ""
            if command == "!include":
                include = literal_argument(arguments).casefold()
                if include not in BUILTIN_INCLUDES or include in includes:
                    raise ValueError("expected each standard NSIS include at most once")
                includes.add(include)
            elif command == "!macro" and arguments == "CheckLocation PREFIX":
                in_location_macro = True
            elif command == "!macroend" and in_location_macro:
                in_location_macro = False
            elif command == "!insertmacro" and arguments in {'CheckLocation ""', 'CheckLocation "un."'}:
                continue
            elif command in {"function", "functionend", "${getparent}"} and in_location_macro:
                continue
            elif command == "section":
                in_section = not arguments
                output_path_set = False
            elif command == "sectionend":
                in_section = False
            elif command == "setoutpath":
                output_path_set = in_section and literal_argument(arguments) == "$INSTDIR"
                if not output_path_set:
                    raise ValueError("expected SetOutPath to select the installation directory")
            elif command == "file":
                if in_location_macro or not in_section or not output_path_set:
                    raise ValueError("File must be in the client installation section under $INSTDIR")
                name = payload_path(literal_argument(arguments))
                key = name.casefold()
                if key not in EXPECTED_PAYLOAD:
                    raise ValueError(f"unexpected File payload: {name}")
                if key in payload:
                    raise ValueError(f"duplicate File payload: {name}")
                payload.add(key)
            elif command == "writeuninstaller":
                if (
                    in_location_macro or not in_section or uninstaller
                    or literal_argument(arguments).casefold() != r"$instdir\uninstall.exe"
                ):
                    raise ValueError("expected one generated Uninstall.exe in the installation section")
                uninstaller = True
            elif command == "icon":
                if payload_path(literal_argument(arguments)).casefold() != "icons/icon.ico":
                    raise ValueError("unexpected source for installer icon")
            elif command == "deleteregvalue":
                if in_section or arguments != r'HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "SystemWorksBackground"':
                    raise ValueError("unexpected startup value removal")
            elif command in NSIS_COMMANDS or (command.endswith(":") and not arguments):
                continue
            else:
                raise ValueError(f"unsupported NSIS directive: {command}")
        except ValueError as error:
            raise ValueError(f"packaging/setup.nsi:{line_number}: {error}") from None

    missing = EXPECTED_PAYLOAD.keys() - payload
    if missing:
        names = ", ".join(EXPECTED_PAYLOAD[key] for key in sorted(missing))
        raise ValueError(f"missing File payload: {names}")
    if not uninstaller or in_location_macro or includes != BUILTIN_INCLUDES:
        raise ValueError("expected the generated uninstaller, completed location macro and standard includes")
    for directory in (root, root / "packaging"):
        if any(path.name.casefold() in includes for path in directory.iterdir()):
            raise ValueError("repository include shadows a standard NSIS header")


def check_path(path):
    if path.resolve() != path:
        raise ValueError(f"unexpected symlink or redirected path: {path.name}")


def read_notice_table(path):
    notices = {}
    for line in path.read_text(encoding="utf-8-sig").splitlines():
        if not line.startswith("|") or line.startswith(("| Composant |", "|---")):
            continue
        if not line.endswith("|"):
            raise ValueError("invalid component row in THIRD_PARTY_NOTICES.md")
        name, version, license_name, _ = (part.strip() for part in line[1:-1].split("|"))
        key = (name, version)
        if not license_name or key in notices:
            raise ValueError(f"invalid or duplicate notice for {name}@{version}")
        notices[key] = license_name
    if not notices:
        raise ValueError("no component rows in THIRD_PARTY_NOTICES.md")
    return notices


def read_sbom(path, lock_path):
    data = json.loads(path.read_text(encoding="utf-8-sig"))
    application = data.get("metadata", {}).get("component", {})
    if data.get("bomFormat") != "CycloneDX" or application.get("name") != "SystemWorks":
        raise ValueError("expected a SystemWorks CycloneDX SBOM")
    with lock_path.open("rb") as lock:
        checksums = {
            (pkg["name"], pkg["version"]): pkg["checksum"]
            for pkg in tomllib.load(lock)["package"] if "checksum" in pkg
        }

    licenses = {}
    source_crates = {}
    for component in data["components"]:
        name, version = component["name"], component["version"]
        key = (name, version)
        if key in licenses or component.get("purl") != f"pkg:cargo/{name}@{version}":
            raise ValueError(f"invalid or duplicate SBOM component for {name}@{version}")
        hashes = [value["content"] for value in component["hashes"] if value["alg"] == "SHA-256"]
        if len(hashes) != 1 or not SHA256.fullmatch(hashes[0]) or hashes[0] != checksums.get(key):
            raise ValueError(f"SBOM checksum differs from Cargo.lock for {name}@{version}")
        properties = [
            prop["value"] for prop in component["properties"]
            if prop["name"] == "cargo:declared-license"
        ]
        if len(properties) != 1 or not properties[0]:
            raise ValueError(f"expected one declared license for {name}@{version}")
        licenses[key] = properties[0]
        if properties[0] == "MPL-2.0":
            source_crates[f"sources/{name}-{version}.crate".casefold()] = hashes[0]
    return licenses, source_crates


def extra_notices(root):
    directory = root / "packaging/notices"
    check_path(directory)
    if not directory.is_dir():
        raise ValueError("missing packaging/notices")
    extras = {"nsis-copying": root / "packaging/NSIS-COPYING"}
    for source in sorted(directory.rglob("*")):
        check_path(source)
        if source.is_file():
            name = source.relative_to(directory).as_posix().casefold()
            if name in extras:
                raise ValueError(f"duplicate additional notice: {name}")
            extras[name] = source
    webview = {
        name for name in extras
        if re.fullmatch(r"microsoft\.web\.webview2-[^/]+/license\.txt", name)
    }
    if len(webview) != 1 or next(iter(webview)).replace("/license.txt", "/notice.txt") not in extras:
        raise ValueError("expected WebView2 LICENSE.txt and NOTICE.txt")
    lucide_license = root / "ui/LUCIDE-LICENSE.txt"
    if (root / "ui/lucide.js").exists() or lucide_license.exists():
        extras["lucide/lucide-license.txt"] = lucide_license
    return extras


def check_archive(root, archive_path, licenses, source_crates):
    if archive_path.stat().st_size > MAX_ZIP_SIZE:
        raise ValueError("notice ZIP exceeds the compressed size limit")
    extras = extra_notices(root)
    groups = {f"{name}-{version}".casefold() for name, version in licenses}
    groups_with_notices = set()
    entries = set()
    with ZipFile(archive_path) as archive:
        members = archive.infolist()
        if len(members) > MAX_ZIP_ENTRIES:
            raise ValueError("notice ZIP exceeds the member count limit")
        if any(member.file_size > MAX_MEMBER_SIZE for member in members):
            raise ValueError("notice ZIP exceeds the size limit for one member")
        if sum(member.file_size for member in members) > MAX_TOTAL_MEMBER_SIZE:
            raise ValueError("notice ZIP exceeds the total uncompressed size limit")
        for entry in members:
            name = entry.filename.casefold()
            parts = name.split("/")
            if (
                entry.orig_filename != entry.filename or "\\" in entry.orig_filename
                or not all(map(clean_segment, parts))
                or stat.S_ISLNK(entry.external_attr >> 16)
            ):
                raise ValueError(f"unsafe ZIP member path: {name!r}")
            if name in entries:
                raise ValueError(f"duplicate ZIP member: {name}")
            entries.add(name)
            if entry.compress_type not in {ZIP_STORED, ZIP_DEFLATED} or entry.flag_bits & 1:
                raise ValueError(f"unsupported compression or encryption in ZIP member: {name}")
            if name in source_crates:
                with archive.open(entry) as stream:
                    checksum = hashlib.file_digest(stream, "sha256").hexdigest()
                if checksum != source_crates[name]:
                    raise ValueError(f"MPL source archive checksum differs from Cargo.lock: {name}")
                continue
            if name not in extras and (len(parts) < 2 or parts[0] not in groups):
                raise ValueError(f"unexpected ZIP content: {name}")
            basename = parts[-1]
            if not NOTICE_NAME.search(basename) or Path(basename).suffix not in NOTICE_SUFFIXES:
                raise ValueError(f"ZIP member is not a notice file: {name}")
            data = archive.read(entry)
            if not data.strip() or b"\0" in data or PRIVATE_KEY.search(data):
                raise ValueError(f"invalid notice contents: {name}")
            text = data.decode("utf-8-sig").replace("\r\n", "\n").replace("\r", "\n")
            if name in extras:
                path = extras[name]
                check_path(path)
                if text != path.read_text(encoding="utf-8-sig"):
                    raise ValueError(f"ZIP member differs from its source notice: {name}")
            groups_with_notices.add(parts[0])
    missing = extras.keys() | source_crates.keys()
    if missing - entries:
        raise ValueError("missing ZIP members: " + ", ".join(sorted(missing - entries)))
    if groups - groups_with_notices:
        raise ValueError("missing component notices in ZIP: " + ", ".join(sorted(groups - groups_with_notices)))
    return len(entries)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("project", type=Path, help="SystemWorks project directory")
    args = parser.parse_args()
    try:
        root = args.project.resolve()
        for name in (*CLIENT_FILES, *NOTICE_FILES, "packaging/setup.nsi", "Cargo.lock"):
            check_path(root / name)
        check_recipe(root, (root / "packaging/setup.nsi").read_text(encoding="utf-8-sig"))
        notices = read_notice_table(root / NOTICE_FILES[0])
        licenses, sources = read_sbom(root / NOTICE_FILES[2], root / "Cargo.lock")
        if notices != licenses:
            differences = {
                key for key in notices.keys() | licenses.keys()
                if notices.get(key) != licenses.get(key)
            }
            names = ", ".join(f"{name}@{version}" for name, version in sorted(differences))
            raise ValueError(f"notice table differs from SBOM for {names}")
        count = check_archive(root, root / NOTICE_FILES[1], licenses, sources)
    except (
        OSError, ValueError, BadZipFile, KeyError, TypeError, AttributeError,
        RuntimeError, EOFError, ZipCompressionError,
    ) as error:
        print(f"Package audit failed: {error}", file=sys.stderr)
        return 1
    print(f"NSIS inventory verified: {len(CLIENT_FILES)} client executables, {len(NOTICE_FILES)} notice files, "
          f"{len(licenses)} SBOM components, {count} ZIP members.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
