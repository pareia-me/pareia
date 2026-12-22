"""Regenera as tabelas de referência em data/ a partir das fontes oficiais.

Uso (a partir da raiz do repositório):

    python3 -I crates/reference/data/update.py crates/reference/data

Só usa a biblioteca padrão do Python e o `pdftotext` (poppler). Os
downloads vão para um diretório temporário novo e são tratados como dados
não confiáveis: só são lidos como JSON, CSV ou texto.
"""

import csv
import io
import json
import shutil
import subprocess
import sys
import tempfile
import unicodedata
import urllib.request
import xml.etree.ElementTree as ET
import zipfile
from pathlib import Path

IBGE = "https://servicodados.ibge.gov.br/api"
STATES_URL = f"{IBGE}/v1/localidades/estados"
MUNICIPALITIES_URL = f"{IBGE}/v1/localidades/municipios"
CNAE_URL = f"{IBGE}/v2/cnae/subclasses"
# Dados abertos do CNPJ (Receita Federal): compartilhamento público.
RFB_SHARE = "https://arquivos.receitafederal.gov.br/public.php/webdav/"
RFB_TOKEN = "YggdBLfdninEJX9"
# Tabela de Natureza Jurídica com acentos e com os códigos de pessoa física
# que não recebem CNPJ.
ESOCIAL_TABLES_URL = (
    "https://www.gov.br/esocial/pt-br/documentacao-tecnica/manuais/"
    "leiautes-do-esocial-v2-5-anexo-i-tabelas-nt-19-2020.pdf"
)
USER_AGENT = "pareia-reference-update"

# Acentos da Tabela de Natureza Jurídica que a Receita publica sem acento,
# para códigos ausentes da tabela do eSocial. Palavra sem acento -> com.
ACCENTS = {
    "Administracao": "Administração",
    "Beneficios": "Benefícios",
    "fisicas": "físicas",
    "Industria": "Indústria",
    "Inovacao": "Inovação",
    "Previdencia": "Previdência",
    "Publica": "Pública",
    "Publico": "Público",
    "Uniao": "União",
}


def fetch(url, dest, auth=None, method="GET"):
    request = urllib.request.Request(url, method=method)
    request.add_header("User-Agent", USER_AGENT)
    if auth is not None:
        import base64

        token = base64.b64encode(f"{auth}:".encode()).decode()
        request.add_header("Authorization", f"Basic {token}")
    if method == "PROPFIND":
        request.add_header("Depth", "1")
    with urllib.request.urlopen(request, timeout=300) as response:
        dest.write_bytes(response.read())
    return dest


def clean(text):
    text = " ".join(text.split())
    if "\t" in text or not text:
        raise SystemExit(f"texto inválido: {text!r}")
    return text


def write(path, rows):
    with path.open("w", encoding="utf-8", newline="\n") as f:
        for row in rows:
            f.write("\t".join(row) + "\n")
    print(f"{path.name}: {len(rows)} linhas")


def states(work, out):
    data = json.loads(fetch(STATES_URL, work / "estados.json").read_text())
    rows = sorted(
        (str(s["id"]), s["sigla"], clean(s["nome"]), s["regiao"]["sigla"])
        for s in data
    )
    if len(rows) != 27:
        raise SystemExit(f"esperadas 27 UFs, vieram {len(rows)}")
    write(out / "states.tsv", rows)
    return {code: abbr for code, abbr, _, _ in rows}


def municipalities(work, out, ufs):
    path = fetch(MUNICIPALITIES_URL, work / "municipios.json")
    rows = []
    for m in json.loads(path.read_text()):
        code = str(m["id"])
        if len(code) != 7 or not code.isdigit() or code[:2] not in ufs:
            raise SystemExit(f"código inválido: {code}")
        rows.append((code, clean(m["nome"])))
    rows.sort()
    write(out / "municipalities.tsv", rows)


def cnae(work, out):
    path = fetch(CNAE_URL, work / "subclasses.json")
    entries = {}

    def add(code, parent, description):
        row = (code, parent, clean(description))
        if entries.setdefault(code, row) != row:
            raise SystemExit(f"CNAE {code} com dados diferentes")

    for s in json.loads(path.read_text()):
        c = s["classe"]
        g = c["grupo"]
        d = g["divisao"]
        e = d["secao"]
        add(e["id"], "", e["descricao"])
        add(d["id"], e["id"], d["descricao"])
        add(g["id"], d["id"], g["descricao"])
        add(c["id"], g["id"], c["descricao"])
        add(s["id"], c["id"], s["descricao"])
    for code, parent, _ in entries.values():
        if parent and not code.startswith(parent) and len(code) != 2:
            raise SystemExit(f"CNAE {code} fora de {parent}")
    # Seções antes dos códigos numéricos; cada nível em ordem de código.
    rows = sorted(entries.values(), key=lambda r: (len(r[0]), r[0]))
    write(out / "cnae.tsv", rows)


def rfb_natures(work):
    listing = fetch(RFB_SHARE, work / "rfb.xml", RFB_TOKEN, "PROPFIND")
    hrefs = [
        el.text
        for el in ET.parse(listing).iter("{DAV:}href")
        if el.text and len(el.text.rstrip("/").rsplit("/", 1)[-1]) == 7
    ]
    month = max(h.rstrip("/").rsplit("/", 1)[-1] for h in hrefs)
    url = f"{RFB_SHARE}{month}/Naturezas.zip"
    path = fetch(url, work / "Naturezas.zip", RFB_TOKEN)
    with zipfile.ZipFile(path) as z:
        (name,) = z.namelist()
        text = z.read(name).decode("latin-1")
    natures = {}
    for code, description in csv.reader(io.StringIO(text), delimiter=";"):
        if code in ("0000", "8885"):  # "não informada"
            continue
        natures[code] = clean(description)
    print(f"Naturezas do CNPJ: {month}, {len(natures)} códigos")
    return natures


def esocial_natures(work):
    pdf = fetch(ESOCIAL_TABLES_URL, work / "esocial.pdf")
    txt = work / "esocial.txt"
    subprocess.run(["pdftotext", "-layout", str(pdf), str(txt)], check=True)
    natures = {}
    inside = False
    for line in txt.read_text().splitlines():
        if "Tabela 21 - Natureza Jurídica" in line and "..." not in line:
            inside = True
            continue
        if inside and line.strip().startswith("Tabela 22"):
            break
        parts = line.split(maxsplit=1)
        if inside and len(parts) == 2 and len(parts[0]) == 5:
            code = parts[0].replace("-", "")
            if code.isdigit():
                natures[code] = clean(parts[1])
    print(f"Naturezas do eSocial: {len(natures)} códigos")
    return natures


def plain(text):
    decomposed = unicodedata.normalize("NFKD", text)
    return "".join(c for c in decomposed if not unicodedata.combining(c))


def accented(text):
    return " ".join(ACCENTS.get(word, word) for word in text.split())


def legal_natures(work, out):
    rfb = rfb_natures(work)
    esocial = esocial_natures(work)
    rows = []
    for code, description in rfb.items():
        other = esocial.get(code)
        if other and plain(other).casefold() == plain(description).casefold():
            description = other
        else:
            description = accented(description)
        rows.append((code, "S", description))
    # Pessoas físicas sem CNPJ (segurado especial, contribuinte individual,
    # leiloeiro): só existem na tabela completa.
    for code, description in esocial.items():
        if code.startswith("4") and code not in rfb:
            rows.append((code, "N", description))
    rows.sort()
    write(out / "legal_natures.tsv", rows)


def main():
    out = Path(sys.argv[1])
    work = Path(tempfile.mkdtemp(prefix="pareia-reference-"))
    try:
        ufs = states(work, out)
        municipalities(work, out, ufs)
        cnae(work, out)
        legal_natures(work, out)
    finally:
        shutil.rmtree(work)


if __name__ == "__main__":
    main()
