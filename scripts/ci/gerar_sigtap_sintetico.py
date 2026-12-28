#!/usr/bin/env python3
"""Gera ZIPs SIGTAP 100% sintéticos (nomes e valores inventados) com o leiaute real de colunas.
Serve só à varredura de telas no CI; nenhum dado oficial ou de paciente. Uso: gerar_sigtap_sintetico.py <pasta>"""
import io, sys, zipfile, pathlib, random

def leiaute(cols):
    s, ini = "Coluna,Tamanho,Inicio,Fim,Tipo\r\n", 1
    for n, t, tipo in cols:
        s += f"{n},{t},{ini},{ini + t - 1},{tipo}\r\n"; ini += t
    return s.encode("latin-1")

def linha(cols, vals):
    out = ""
    for (n, t, tipo), v in zip(cols, vals):
        v = str(v)
        out += (v.rjust(t, "0") if tipo == "NUMBER" else v.ljust(t))[:t]
    return out

def tabela(cols, regs):
    return leiaute(cols), ("\r\n".join(linha(cols, r) for r in regs) + "\r\n").encode("latin-1")

V, N, C = "VARCHAR2", "NUMBER", "CHAR"
GRUPOS = [("01", "Ações de promoção e prevenção em saúde"), ("02", "Procedimentos com finalidade diagnóstica"),
          ("03", "Procedimentos clínicos"), ("04", "Procedimentos cirúrgicos"), ("05", "Transplantes de órgãos, tecidos e células")]
PARTES = ["consulta", "atendimento", "tratamento", "exame", "avaliação", "acompanhamento", "procedimento", "cirurgia"]
COMPLEMENTOS = ["de média complexidade em paciente com condição crônica estabilizada",
                "ambulatorial com acompanhamento multiprofissional em unidade especializada de referência",
                "em regime de internação hospitalar com permanência prolongada e suporte intensivo",
                "de alta complexidade com uso de material especial e equipe multiprofissional completa"]

def proc(comp, i):
    rnd = random.Random(i)
    g = 1 + i % 5
    cod = f"{g:02d}{1 + i % 4:02d}{1 + i % 3:02d}{i:03d}{i % 10}"
    nome = f"{PARTES[i % 8].capitalize()} {COMPLEMENTOS[i % 4]} ({i})".upper() if i % 3 else f"{PARTES[i % 8].capitalize()} simples {i}".upper()
    sa = rnd.choice([0, 1000, 4500, 25000, 4800000]) if i % 7 else 4800000
    sh = rnd.choice([0, 12000, 450000, 120025000]) if i % 5 == 0 else 0
    sp = rnd.choice([0, 8000, 90000, 15000000]) if i % 5 == 0 else 0
    if comp == "202602" and i % 6 == 0: sa += 500          # reajuste
    if comp == "202603" and i % 9 == 0: sa += 1500
    return cod, nome, str(1 + i % 3), "IMF"[i % 3], 1 + i % 9, i % 30, 0, i % 12, 99 if i % 2 else 130, sh, sa, sp, f"{1 + i % 6:02d}", f"{i % 3:06d}", i % 5, comp

def gerar(pasta, comps=("202601", "202602", "202603")):
    pasta = pathlib.Path(pasta); pasta.mkdir(parents=True, exist_ok=True)
    cg = [("CO_GRUPO", 2, V), ("NO_GRUPO", 100, V), ("DT_COMPETENCIA", 6, C)]
    csg = [("CO_GRUPO", 2, V), ("CO_SUB_GRUPO", 2, V), ("NO_SUB_GRUPO", 100, V), ("DT_COMPETENCIA", 6, C)]
    cfo = [("CO_GRUPO", 2, V), ("CO_SUB_GRUPO", 2, V), ("CO_FORMA_ORGANIZACAO", 2, V), ("NO_FORMA_ORGANIZACAO", 100, V), ("DT_COMPETENCIA", 6, C)]
    cp = [("CO_PROCEDIMENTO", 10, V), ("NO_PROCEDIMENTO", 250, V), ("TP_COMPLEXIDADE", 1, V), ("TP_SEXO", 1, V), ("QT_MAXIMA_EXECUCAO", 4, N),
          ("QT_DIAS_PERMANENCIA", 4, N), ("QT_PONTOS", 4, N), ("VL_IDADE_MINIMA", 4, N), ("VL_IDADE_MAXIMA", 4, N), ("VL_SH", 10, N),
          ("VL_SA", 10, N), ("VL_SP", 10, N), ("CO_FINANCIAMENTO", 2, V), ("CO_RUBRICA", 6, V), ("QT_TEMPO_PERMANENCIA", 4, N), ("DT_COMPETENCIA", 6, C)]
    cfi = [("CO_FINANCIAMENTO", 2, V), ("NO_FINANCIAMENTO", 100, V), ("DT_COMPETENCIA", 6, C)]
    cr = [("CO_RUBRICA", 6, V), ("NO_RUBRICA", 100, V), ("DT_COMPETENCIA", 6, C)]
    ccid = [("CO_CID", 4, V), ("NO_CID", 100, V), ("TP_AGRAVO", 1, V), ("TP_SEXO", 1, V), ("TP_ESTADIO", 1, V), ("VL_CAMPOS_IRRADIADOS", 4, N), ("DT_COMPETENCIA", 6, C)]
    creg = [("CO_REGISTRO", 2, V), ("NO_REGISTRO", 50, V), ("DT_COMPETENCIA", 6, C)]
    crpr = [("CO_PROCEDIMENTO", 10, V), ("CO_REGISTRO", 2, V), ("DT_COMPETENCIA", 6, C)]
    crpc = [("CO_PROCEDIMENTO", 10, V), ("CO_CID", 4, V), ("ST_PRINCIPAL", 1, V), ("DT_COMPETENCIA", 6, C)]
    for comp in comps:
        n = 60 + 4 * comps.index(comp)
        procs = [proc(comp, i) for i in range(1, n + 1)]
        tabs = {
            "tb_grupo": tabela(cg, [(c, nm, comp) for c, nm in GRUPOS]),
            "tb_sub_grupo": tabela(csg, [(g, f"{s:02d}", f"Subgrupo sintético {g}.{s}", comp) for g, _ in GRUPOS for s in range(1, 5)]),
            "tb_forma_organizacao": tabela(cfo, [(g, f"{s:02d}", f"{f:02d}", f"Forma de organização sintética {g}.{s}.{f}", comp) for g, _ in GRUPOS for s in range(1, 5) for f in range(1, 4)]),
            "tb_procedimento": tabela(cp, procs),
            "tb_financiamento": tabela(cfi, [(f"{k:02d}", f"Financiamento sintético {k}", comp) for k in range(1, 7)]),
            "tb_rubrica": tabela(cr, [(f"{k:06d}", f"Rubrica sintética {k}", comp) for k in range(3)]),
            "tb_cid": tabela(ccid, [(f"A{k:02d}0", f"Doença sintética número {k}", "A", "I", "0", 0, comp) for k in range(1, 21)]),
            "tb_registro": tabela(creg, [("01", "BPA (Consolidado)", comp), ("02", "BPA (Individualizado)", comp), ("03", "AIH (Procedimento Principal)", comp)]),
            "rl_procedimento_registro": tabela(crpr, [(p[0], f"{1 + k % 3:02d}", comp) for k, p in enumerate(procs)]),
            "rl_procedimento_cid": tabela(crpc, [(p[0], f"A{1 + k % 20:02d}0", "S", comp) for k, p in enumerate(procs)]),
        }
        H = ["0601", "0602", "0701", "0702", "0801"]
        tabs["tb_habilitacao"] = tabela([("CO_HABILITACAO", 4, V), ("NO_HABILITACAO", 150, V), ("DT_COMPETENCIA", 6, C)], [(h, f"Habilitação sintética {h} em serviço de referência estadual", comp) for h in H])
        tabs["tb_grupo_habilitacao"] = tabela([("NU_GRUPO_HABILITACAO", 4, V), ("NO_GRUPO_HABILITACAO", 100, V), ("DT_COMPETENCIA", 6, C)], [(f"{k:04d}", f"Grupo de habilitação sintético {k}", comp) for k in range(1, 4)])
        tabs["rl_procedimento_habilitacao"] = tabela([("CO_PROCEDIMENTO", 10, V), ("CO_HABILITACAO", 4, V), ("NU_GRUPO_HABILITACAO", 4, V), ("DT_COMPETENCIA", 6, C)], [(p[0], H[k % 5], f"{1 + k % 3:04d}", comp) for k, p in enumerate(procs) if k % 2 == 0])
        tabs["tb_servico"] = tabela([("CO_SERVICO", 3, V), ("NO_SERVICO", 120, V), ("DT_COMPETENCIA", 6, C)], [(f"{100 + k}", f"Serviço especializado sintético {k}", comp) for k in range(1, 7)])
        tabs["tb_servico_classificacao"] = tabela([("CO_SERVICO", 3, V), ("CO_CLASSIFICACAO", 3, V), ("NO_CLASSIFICACAO", 150, V), ("DT_COMPETENCIA", 6, C)], [(f"{100 + k}", "001", f"Classificação sintética do serviço {k}", comp) for k in range(1, 7)])
        tabs["rl_procedimento_servico"] = tabela([("CO_PROCEDIMENTO", 10, V), ("CO_SERVICO", 3, V), ("CO_CLASSIFICACAO", 3, V), ("DT_COMPETENCIA", 6, C)], [(p[0], f"{101 + k % 6}", "001", comp) for k, p in enumerate(procs) if k % 3 == 0])
        tabs["tb_tipo_leito"] = tabela([("CO_TIPO_LEITO", 2, V), ("NO_TIPO_LEITO", 60, V), ("DT_COMPETENCIA", 6, C)], [(f"{k:02d}", f"Leito sintético {k}", comp) for k in range(1, 5)])
        tabs["rl_procedimento_leito"] = tabela([("CO_PROCEDIMENTO", 10, V), ("CO_TIPO_LEITO", 2, V), ("DT_COMPETENCIA", 6, C)], [(p[0], f"{1 + k % 4:02d}", comp) for k, p in enumerate(procs) if k % 4 == 0])
        tabs["tb_ocupacao"] = tabela([("CO_OCUPACAO", 6, V), ("NO_OCUPACAO", 150, V), ("DT_COMPETENCIA", 6, C)], [(f"22{k:04d}", f"Médico sintético especialista {k}", comp) for k in range(1, 6)])
        tabs["rl_procedimento_ocupacao"] = tabela([("CO_PROCEDIMENTO", 10, V), ("CO_OCUPACAO", 6, V), ("DT_COMPETENCIA", 6, C)], [(p[0], f"22{1 + k % 5:04d}", comp) for k, p in enumerate(procs)])
        buf = io.BytesIO()
        with zipfile.ZipFile(buf, "w", zipfile.ZIP_DEFLATED) as z:
            for nome, (lay, dados) in tabs.items():
                z.writestr(f"{nome}_layout.txt", lay); z.writestr(f"{nome}.txt", dados)
        (pasta / f"TabelaUnificada_{comp}_v{comp[2:]}010001.zip").write_bytes(buf.getvalue())

if __name__ == "__main__":
    gerar(sys.argv[1])
