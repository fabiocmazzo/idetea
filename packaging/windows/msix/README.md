# IdeTea na Microsoft Store

O workflow Versão produz o artefato store-msix-x64. Extraia o ZIP e envie só o MSIX em Packages do produto 9NT6ZPN5MHDH. O artefato não tem assinatura para instalação direta. A Store assina a distribuição. O workflow não envia à loja.

O script usa Python 3.11+, Windows SDK x64 ou makemsix no Linux. Para reproduzir na raiz do repositório, extraia o ZIP portátil oficial da mesma versão em dist e rode, ajustando a versão conforme Cargo.toml.

    python packaging/windows/msix/build.py dist/idetea-0.25.1-x86_64-windows

A saída fica em store/. O script substitui a versão do manifesto por (major+1).minor.patch.0. Para atualizar os ícones após mudar o SVG, rode bash packaging/windows/msix/icons.sh com Inkscape disponível e versione os PNGs.

O manifesto usa Windows Desktop x64 a partir do build 19041, en-US como recurso padrão e runFullTrust. O pacote não executa o Inno Setup e não reproduz o menu de contexto dele. No lugar da opção de PATH, o manifesto declara o alias de execução idetea.exe: o Windows o coloca em %LOCALAPPDATA%\Microsoft\WindowsApps, que já está no PATH, e idetea passa a funcionar em qualquer terminal (inclusive para os agentes: idetea ask, idetea run e os hooks). O alias pode ser desligado em Configurações, Aplicativos, Aliases de execução do aplicativo. Teste em Windows antes de publicar, incluindo terminal, projetos, Git, LSP e persistência das configurações. Para teste local, assine uma cópia com um certificado de desenvolvimento confiável no ambiente de teste, cujo Subject corresponda ao Publisher.
