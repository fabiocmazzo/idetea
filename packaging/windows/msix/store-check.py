#!/usr/bin/env python3
"""Diz se uma versão tem mudanças para o Windows desde o último envio à Microsoft Store.

O último envio fica em packaging/windows/msix/store-version (atualize depois de cada envio no Partner Center).
Lista os commits entre a tag dessa versão e a referência pedida que mexem em algo que chega ao Windows, e sugere
enviar ou esperar. Só a biblioteca padrão; precisa do histórico e das tags do git.

Uso: python3 packaging/windows/msix/store-check.py [--ref v0.28.0] [--github]
  --github  escreve o resumo em Markdown em $GITHUB_STEP_SUMMARY e um aviso (::notice) no run.
"""

import argparse
import os
import re
import subprocess
import sys
from datetime import datetime, timezone
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent.parent
DAYS = 14  # depois disso, mudanças acumuladas já valem um envio

# Não chegam ao usuário do Windows: documentação, site, CI, ferramentas, pacotes de outros sistemas.
IGNORE_PREFIX = (
    "docs/", "site/", ".github/", "tools/", ".idetea/", "assets/ms-store/",
    "packaging/AppRun", "packaging/dist.sh", "packaging/install.sh",
    "packaging/windows/msix/store-version", "packaging/windows/msix/store-check.py",
)
IGNORE_NAME = (".gitignore", ".gitattributes")
# Código que só compila (ou só é usado) no Linux e no macOS.
NOT_WINDOWS = (
    "crates/ext/tea-ext-terminal/src/host.rs",
    "crates/ext/tea-ext-terminal/src/runs.rs",
    "crates/ext/tea-ext-terminal/src/runs_panel.rs",
    "crates/tea-pty-host/src/unix.rs",
    "crates/iced_term/src/remote.rs",
    "crates/tea-core/src/procs.rs",
)
# Commits do processo de release, sem mudança de comportamento.
SKIP_SUBJECT = re.compile(r"^(Versão \d|docs: instalação aponta)")


def git(*args: str) -> str:
    return subprocess.run(["git", *args], cwd=ROOT, check=True, capture_output=True, text=True).stdout


def reaches_windows(path: str) -> bool:
    if path.startswith(IGNORE_PREFIX) or path in NOT_WINDOWS:
        return False
    name = path.rsplit("/", 1)[-1]
    return not (name.endswith(".md") or name in IGNORE_NAME)


def check(ref: str) -> tuple[str, list[str], str]:
    """(versão enviada, commits relevantes, sugestão em uma linha)."""
    sent = (HERE / "store-version").read_text().strip()
    base = f"v{sent}"
    try:
        git("rev-parse", "--verify", "--quiet", f"{base}^{{commit}}")
    except subprocess.CalledProcessError:
        sys.exit(f"store-check: a tag {base} (de store-version) não existe aqui; o checkout tem as tags?")
    commits = []
    for line in git("log", "--no-merges", "--format=%h\t%s", f"{base}..{ref}").splitlines():
        sha, subject = line.split("\t", 1)
        if SKIP_SUBJECT.match(subject):
            continue
        files = git("show", "--name-only", "--format=", sha).split()
        if any(reaches_windows(f) for f in files):
            commits.append(f"{subject} ({sha})")
    when = datetime.fromisoformat(git("log", "-1", "--format=%cI", base).strip())
    days = (datetime.now(timezone.utc) - when).days
    fixes = [c for c in commits if c.startswith("fix")]
    if not commits:
        advice = f"Nada novo para o Windows desde a {base}, a última enviada à Store: não precisa enviar."
    elif fixes:
        advice = f"{len(commits)} mudança(s) para o Windows desde a {base}, com {len(fixes)} correção(ões): vale enviar à Store."
    elif days >= DAYS:
        advice = f"{len(commits)} mudança(s) para o Windows desde a {base}, enviada há {days} dias: vale enviar à Store."
    else:
        advice = (f"{len(commits)} mudança(s) para o Windows desde a {base}, enviada há {days} dias: "
                  f"pode esperar e juntar com as próximas (ou enviar, se alguma for importante).")
    return sent, commits, advice


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--ref", default="HEAD", help="até onde olhar (padrão: HEAD)")
    parser.add_argument("--github", action="store_true", help="resumo e aviso no GitHub Actions")
    args = parser.parse_args()
    sent, commits, advice = check(args.ref)
    lines = [advice]
    if commits:
        lines += ["", f"Commits desde a v{sent}:"] + [f"- {c}" for c in commits]
        lines += ["", "Ao enviar, grave a versão em packaging/windows/msix/store-version."]
    print("\n".join(lines))
    if args.github:
        print(f"::notice title=Microsoft Store::{advice}")
        summary = os.environ.get("GITHUB_STEP_SUMMARY")
        if summary:
            with open(summary, "a", encoding="utf-8") as out:
                out.write("## Microsoft Store\n\n" + "\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
