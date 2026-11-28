"""Generate the Windows build inventory from Cargo.lock and checksum-verified crates."""
import hashlib
import json
import subprocess
import tarfile
import tomllib
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
TARGET = "x86_64-pc-windows-msvc"

def main():
    metadata = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--locked", "--offline", "--format-version", "1",
         "--filter-platform", TARGET], cwd=ROOT))
    lock = tomllib.loads((ROOT / "Cargo.lock").read_text(encoding="utf8"))
    hashes = {(p["name"], p["version"]): p["checksum"] for p in lock["package"] if "checksum" in p}
    notices = ["# Notices des composants tiers", "",
               "Inventaire conservateur de la résolution Cargo pour Windows x64, outils de construction compris.",
               "Les textes et attributions présents dans les archives originales sont fournis dans THIRD_PARTY_LICENSES.zip.",
               "Le dossier sources/ de cette archive contient les cinq distributions sources MPL exactes, non modifiées.",
               "La nomenclature logicielle et les empreintes SHA-256 figurent dans docs/SBOM.cdx.json.",
               "Les icônes Lucide 1.81.0 conservent les avis ISC et MIT dans le dossier lucide/ de cette archive.",
               "Le moteur WebView2 préinstallé et les polices système restent fournis par Windows.",
               "Le programme d’installation contient le stub de NSIS. Voir aussi NSIS-COPYING dans l’archive.",
               "", "| Composant | Version | Déclaration de licence | Projet |", "|---|---|---|---|"]
    components = []
    with zipfile.ZipFile(ROOT / "THIRD_PARTY_LICENSES.zip", "w", zipfile.ZIP_DEFLATED) as output:
        for pkg in sorted(metadata["packages"], key=lambda p:(p["name"],p["version"])):
            if not pkg["source"]:
                continue
            name, ver = pkg["name"], pkg["version"]
            checksum = hashes[(name, ver)]
            src = Path(pkg["manifest_path"]).parent
            crate = src.parents[2] / "cache" / src.parent.name / (src.name + ".crate")
            if hashlib.file_digest(crate.open("rb"),"sha256").hexdigest() != checksum:
                raise ValueError(f"Checksum mismatch: {name}")
            with tarfile.open(crate) as archive:
                for item in archive:
                    basename = Path(item.name).name.upper()
                    if item.isfile() and any(k in basename for k in ("LICENSE","COPYING","NOTICE","COPYRIGHT","UNLICENSE")):
                        output.writestr(item.name, archive.extractfile(item).read())
            if pkg["license"] == "MPL-2.0":
                output.write(crate, "sources/" + crate.name)
            link = pkg.get("repository") or f"https://crates.io/crates/{name}/{ver}"
            notices.append(f"| {name} | {ver} | {pkg['license']} | [Source]({link}) |")
            components.append({"type":"library","name":name,"version":ver,"purl":f"pkg:cargo/{name}@{ver}",
               "hashes":[{"alg":"SHA-256","content":checksum}],
               "properties":[{"name":"cargo:declared-license","value":pkg["license"] or "undetermined"}]})
        for extra in sorted((ROOT/"packaging/notices").rglob("*")):
            if extra.is_file():
                output.write(extra, str(extra.relative_to(ROOT/"packaging/notices")))
        output.write(ROOT / "packaging" / "NSIS-COPYING","NSIS-COPYING")
        output.write(ROOT / "ui" / "LUCIDE-LICENSE.txt","lucide/LUCIDE-LICENSE.txt")
    (ROOT/"THIRD_PARTY_NOTICES.md").write_text("\n".join(notices)+"\n",encoding="utf8")
    bom = {"bomFormat":"CycloneDX","specVersion":"1.5","version":1,
           "metadata":{"component":{"type":"application","name":"SystemWorks","version":"0.1.0"}},"components":components}
    (ROOT/"docs/SBOM.cdx.json").write_text(json.dumps(bom,indent=2)+"\n",encoding="utf8")
    print(len(components), "registry archives verified")

if __name__ == "__main__":
    main()

