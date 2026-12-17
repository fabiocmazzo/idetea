"""Build the Microsoft Store artifact from the portable x64 directory."""
import base64
import hashlib
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib
from xml.etree import ElementTree as ET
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


def verify(package, exe):
    with ZipFile(package) as z:
        if z.read("idetea.exe") != exe.read_bytes():
            raise ValueError("Executable differs from the portable build")
        blocks = ET.fromstring(z.read("AppxBlockMap.xml"))
        for item in blocks:
            name = item.attrib["Name"].replace(chr(92), "/")
            with z.open(name) as f:
                for block in item:
                    digest = hashlib.sha256(f.read(65536)).digest()
                    if digest != base64.b64decode(block.attrib["Hash"]):
                        raise ValueError(f"Invalid block in {name}")
                if f.read(1):
                    raise ValueError(f"Unexpected extra data in {name}")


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
        verify(package, source / "idetea.exe")
        shutil.copyfile(package, output)
    print(output)


if __name__ == "__main__":
    main(Path(sys.argv[1]))
