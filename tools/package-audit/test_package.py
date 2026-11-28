import hashlib
import json
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo


CHECKER = Path(__file__).with_name("check_package.py")
CLIENT = r'  File "..\target\release\SystemWorks.exe"'
RECIPE = r'''!include "LogicLib.nsh"
!include "FileFunc.nsh"
!macro CheckLocation PREFIX
Function ${PREFIX}CheckLocation
FunctionEnd
!macroend
!insertmacro CheckLocation ""
Section
  SetOutPath "$INSTDIR"
  File "..\target\release\SystemWorks.exe"
  File "..\target\release\sw-report.exe"
  File "..\THIRD_PARTY_NOTICES.md"
  File "..\THIRD_PARTY_LICENSES.zip"
  File "..\docs\SBOM.cdx.json"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
SectionEnd
'''
WEBVIEW = "Microsoft.Web.WebView2-1.0.0"
CRATE = b"synthetic source content"
CHECKSUM = hashlib.sha256(CRATE).hexdigest()


class PackageAuditTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.recipe_path = self.root / "packaging/setup.nsi"
        self.sbom_path = self.root / "docs/SBOM.cdx.json"
        self.write("packaging/setup.nsi", RECIPE)
        self.write("packaging/NSIS-COPYING", "NSIS notice\n")
        self.write(f"packaging/notices/{WEBVIEW}/LICENSE.txt", "WebView license\n")
        self.write(f"packaging/notices/{WEBVIEW}/NOTICE.txt", "WebView notice\n")
        self.write(
            "THIRD_PARTY_NOTICES.md",
            "| Composant | Version | Déclaration de licence | Projet |\n"
            "|---|---|---|---|\n"
            "| example | 1.0.0 | MPL-2.0 | synthetic |\n",
        )
        self.write(
            "Cargo.lock",
            f'[[package]]\nname = "example"\nversion = "1.0.0"\nchecksum = "{CHECKSUM}"\n',
        )
        self.sbom = {
            "bomFormat": "CycloneDX",
            "metadata": {"component": {"name": "SystemWorks"}},
            "components": [{
                "name": "example",
                "version": "1.0.0",
                "purl": "pkg:cargo/example@1.0.0",
                "hashes": [{"alg": "SHA-256", "content": CHECKSUM}],
                "properties": [{"name": "cargo:declared-license", "value": "MPL-2.0"}],
            }],
        }
        self.sbom_path.parent.mkdir()
        self.sbom_path.write_text(json.dumps(self.sbom), encoding="utf-8")
        self.entries = {
            "NSIS-COPYING": "NSIS notice\r\n",
            f"{WEBVIEW}/LICENSE.txt": "WebView license\r\n",
            f"{WEBVIEW}/NOTICE.txt": "WebView notice\r\n",
            "example-1.0.0/LICENSE": "Package license\n",
            "sources/example-1.0.0.crate": CRATE,
        }
        self.write_zip()

    def write(self, name, contents):
        path = self.root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(contents, encoding="utf-8")

    def write_zip(self):
        with ZipFile(self.root / "THIRD_PARTY_LICENSES.zip", "w") as archive:
            for name, data in self.entries.items():
                entry = ZipInfo(name)
                entry.filename = name  # Preserve deliberate Windows separators in malformed entries.
                archive.writestr(entry, data)

    def run_checker(self):
        return subprocess.run(
            [sys.executable, "-B", str(CHECKER), str(self.root)],
            capture_output=True,
            encoding="utf-8",
            env={**os.environ, "PYTHONIOENCODING": "utf-8"},
        )

    def reject(self, message):
        result = self.run_checker()
        self.assertEqual(result.returncode, 1, result.stdout)
        self.assertIn(message, result.stderr)
        self.assertNotIn("Traceback", result.stderr)

    def test_baseline_without_binaries(self):
        result = self.run_checker()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("2 client executables, 3 notice files, 1 SBOM components, 5 ZIP members", result.stdout)

    def test_windows_case_and_relative_spellings(self):
        recipe = RECIPE.replace(CLIENT, '  fIlE\t"./../TARGET/release/./SYSTEMWORKS.EXE" ; client')
        self.recipe_path.write_bytes(b"\xef\xbb\xbf" + recipe.replace("\n", "\r\n").encode())
        result = self.run_checker()
        self.assertEqual(result.returncode, 0, result.stderr)

    def test_missing_or_duplicate_payload(self):
        for changed, message in (
            ("", "missing File payload: target/release/SystemWorks.exe"),
            (CLIENT + "\n" + r'  File "../TARGET/release/SYSTEMWORKS.EXE"', "duplicate File payload"),
        ):
            with self.subTest(changed=changed):
                self.recipe_path.write_text(RECIPE.replace(CLIENT, changed), encoding="utf-8")
                self.reject(message)

    def test_unknown_payloads_rejected(self):
        for path in ("signing/release.key", "tools/admin.exe", "tests/fixture.json", "driver/system.sys",
                     "target/release/SystemWorksHelper.exe"):
            with self.subTest(path=path):
                changed = CLIENT + f'\n  File "../{path}"'
                self.recipe_path.write_text(RECIPE.replace(CLIENT, changed), encoding="utf-8")
                self.reject("unexpected File payload")

    def test_globs_and_nsis_switches_rejected(self):
        for arguments in (
            '"../target/release/*.exe"', '"../target/release/sw-repor?.exe"',
            '/r "../target/release"', '/oname=SystemWorks.exe "../tools/admin.exe"',
            '/nonfatal "../target/release/SystemWorks.exe"',
            '"../target/release/SystemWorks.exe" "../tests/fixture.json"',
        ):
            with self.subTest(arguments=arguments):
                self.recipe_path.write_text(RECIPE.replace(CLIENT, f"  File {arguments}"), encoding="utf-8")
                self.reject("packaging/setup.nsi:")

    def test_ambiguous_or_escaping_paths_rejected(self):
        for path in (
            "../../target/release/SystemWorks.exe", "target/release/SystemWorks.exe",
            "C:/target/release/SystemWorks.exe", "//host/share/SystemWorks.exe",
            "../target/temp/../release/SystemWorks.exe", "../target/release/SystemWorks.exe.",
            "../target/release/SystemWorks.exe:other", r"${PAYLOAD}\SystemWorks.exe",
        ):
            with self.subTest(path=path):
                self.recipe_path.write_text(RECIPE.replace(CLIENT, f'  File "{path}"'), encoding="utf-8")
                self.reject("expected a literal path")

    def test_other_packaging_directives_require_review(self):
        for line, expected in (
            ('!include "external.nsh"', "expected each standard NSIS include"),
            ('!include "../LogicLib.nsh"', "expected each standard NSIS include"),
            ('!system "fake command"', "unsupported NSIS directive: !system"),
            ("!define Command File", "unsupported NSIS directive: !define"),
            ('${Command} "../extra.txt"', "unsupported NSIS directive: ${command}"),
            ('ReserveFile "../extra.txt"', "unsupported NSIS directive: reservefile"),
            ("OtherPlugin::Start", "unsupported NSIS directive: otherplugin::start"),
            ("/* comment */", "block comments require recipe review"),
            ("; continued " + "\\", "line continuations"),
        ):
            with self.subTest(line=line):
                self.recipe_path.write_text(f"{line}\n{RECIPE}", encoding="utf-8")
                self.reject(expected)

    def test_standard_include_cannot_be_shadowed(self):
        self.write("packaging/LOGICLIB.nsh", "; local header")
        self.reject("repository include shadows a standard NSIS header")

    def test_wrong_output_directory_rejected(self):
        self.recipe_path.write_text(RECIPE.replace('"$INSTDIR"', '"$TEMP"'), encoding="utf-8")
        self.reject("expected SetOutPath to select the installation directory")

    def test_missing_notice_file_rejected(self):
        (self.root / "THIRD_PARTY_NOTICES.md").unlink()
        self.reject("THIRD_PARTY_NOTICES.md")

    def test_notice_table_must_match_sbom(self):
        path = self.root / "THIRD_PARTY_NOTICES.md"
        path.write_text(path.read_text(encoding="utf-8").replace("MPL-2.0", "MIT"), encoding="utf-8")
        self.reject("notice table differs from SBOM for example@1.0.0")

    def test_sbom_checksum_must_match_lock(self):
        self.sbom["components"][0]["hashes"][0]["content"] = "0" * 64
        self.sbom_path.write_text(json.dumps(self.sbom), encoding="utf-8")
        self.reject("SBOM checksum differs from Cargo.lock for example@1.0.0")

    def test_mpl_source_must_match_lock(self):
        self.entries["sources/example-1.0.0.crate"] = b"changed synthetic source"
        self.write_zip()
        self.reject("MPL source archive checksum differs from Cargo.lock")

    def test_zip_must_include_expected_members(self):
        for name in self.entries.copy():
            with self.subTest(name=name):
                previous = self.entries.pop(name)
                self.write_zip()
                self.reject("missing")
                self.entries[name] = previous

    def test_webview_notice_must_exist_in_source_tree(self):
        (self.root / "packaging/notices" / WEBVIEW / "NOTICE.txt").unlink()
        del self.entries[f"{WEBVIEW}/NOTICE.txt"]
        self.write_zip()
        self.reject("expected WebView2 LICENSE.txt and NOTICE.txt")

    def test_additional_notices_must_match_zip(self):
        self.entries["NSIS-COPYING"] = "changed notice"
        self.write_zip()
        self.reject("ZIP member differs from its source notice")

    def test_lucide_notice_is_required_when_vendored(self):
        self.write("ui/lucide.js", "synthetic")
        self.reject("missing ZIP members: lucide/lucide-license.txt")
        self.write("ui/LUCIDE-LICENSE.txt", "Lucide notice\n")
        self.entries["lucide/LUCIDE-LICENSE.txt"] = "Lucide notice\r\n"
        self.write_zip()
        result = self.run_checker()
        self.assertEqual(result.returncode, 0, result.stderr)

    def test_lucide_notice_must_match_zip(self):
        self.write("ui/LUCIDE-LICENSE.txt", "Lucide notice\n")
        self.entries["lucide/LUCIDE-LICENSE.txt"] = "changed notice\n"
        self.write_zip()
        self.reject("ZIP member differs from its source notice: lucide/lucide-license.txt")

    def test_zip_rejects_case_collision_traversal_and_extra_payload(self):
        for name, message in (
            ("nsis-copying", "duplicate ZIP member"),
            ("example-1.0.0/../LICENSE", "unsafe ZIP member path"),
            (r"example-1.0.0\LICENSE.txt", "unsafe ZIP member path"),
            ("example-1.0.0/LICENSE.pem", "ZIP member is not a notice file"),
            ("extra/LICENSE", "unexpected ZIP content"),
        ):
            with self.subTest(name=name):
                self.entries[name] = "unexpected content"
                self.write_zip()
                self.reject(message)
                del self.entries[name]

    def test_zip_rejects_private_key_marker_in_a_notice(self):
        self.entries["example-1.0.0/LICENSE"] = "-----BEGIN PRIVATE KEY-----\nsynthetic\n"
        self.write_zip()
        self.reject("invalid notice contents")

    def test_zip_rejects_too_many_entries(self):
        with ZipFile(self.root / "THIRD_PARTY_LICENSES.zip", "w") as archive:
            for index in range(4097):
                archive.writestr(f"example-1.0.0/LICENSE-{index}.txt", "notice")
        self.reject("member count limit")

    def test_zip_rejects_oversized_entry(self):
        with ZipFile(self.root / "THIRD_PARTY_LICENSES.zip", "w", ZIP_DEFLATED) as archive:
            archive.writestr("example-1.0.0/LICENSE.txt", b"x" * (8 * 1024 * 1024 + 1))
        self.reject("size limit for one member")

    def test_zip_rejects_oversized_total_content(self):
        data = b"x" * (8 * 1024 * 1024)
        with ZipFile(self.root / "THIRD_PARTY_LICENSES.zip", "w", ZIP_DEFLATED) as archive:
            for index in range(9):
                archive.writestr(f"example-1.0.0/LICENSE-{index}.txt", data)
        self.reject("total uncompressed size limit")


if __name__ == "__main__":
    unittest.main()
