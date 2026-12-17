"""Build the Microsoft Store artifact from the portable x64 directory."""
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib
from zipfile import ZipFile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]


def package_version(version):
    if not re.fullmatch(r'[0-9]+\.[0-9]+\.[0-9]+', version):
        raise ValueError("Expected a stable major.minor.patch release")
    major, minor, patch = map(int, version.split('.'))
    if max(major + 1, minor, patch) > 65535:
        raise ValueError("MSIX version component overflow")
    return f"{major+1}.{minor}.{patch}.0"


def verify(package, exe, version):
    """O que a loja vai receber: o executável do zip portátil e o manifesto com a versão e o alias."""
    with ZipFile(package) as z:
        if z.read("idetea.exe") != exe.read_bytes():
            raise ValueError("Executable differs from the portable build")
        names = set(z.namelist())
        for required in ("AppxManifest.xml", "AppxBlockMap.xml", "[Content_Types].xml"):
            if required not in names:
                raise ValueError(f"Missing {required}")
        manifest = z.read("AppxManifest.xml").decode("utf-8")
    if f'Version="{version}"' not in manifest:
        raise ValueError("Package version not in the manifest")
    if 'Alias="idetea.exe"' not in manifest:
        raise ValueError("Execution alias missing from the manifest")


def main(source):
    version = tomllib.loads((ROOT / "Cargo.toml").read_text("utf-8"))["workspace"]["package"]["version"]
    if source.name != f"idetea-{version}-x86_64-windows":
        raise ValueError("Expected the portable release directory for " + version)
    output = ROOT / "store" / f"IdeTea-{version}-x64.msix"
    output.parent.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory() as tmp:
        stage = Path(tmp) / "app"
        shutil.copytree(source, stage)
        shutil.copytree(HERE / "Assets", stage / "Assets")
        template = (HERE / "AppxManifest.xml").read_text("utf-8")
        manifest = re.sub(r'\bVersion="[0-9.]+"', f'Version="{package_version(version)}"', template, count=1)
        (stage / "AppxManifest.xml").write_text(manifest, encoding="utf-8")
        package = Path(tmp) / output.name
        if os.name == "nt":
            sdk = Path(os.environ["ProgramFiles(x86)"]) / "Windows Kits/10/bin"
            tools = list(sdk.glob("10.0.*/x64/makeappx.exe"))
            tool = max(tools, key=lambda p: tuple(map(int, p.parents[1].name.split("."))))
            subprocess.run([tool, "pack", "/d", stage, "/p", package, "/o"], check=True)
        else:
            subprocess.run(["makemsix", "pack", "-d", stage, "-p", package], check=True)
        verify(package, source / "idetea.exe", package_version(version))
        shutil.copyfile(package, output)
    print(output)


if __name__ == "__main__":
    main(Path(sys.argv[1]))
