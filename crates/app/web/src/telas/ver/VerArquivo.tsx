import { useState } from "react";
import { useMutation } from "@tanstack/react-query";
import { verAbrir, verEscolher, verPagina } from "../../api/comandos";
import type { PaginaVer, ResumoVer } from "../../api/tipos";
import { Botao } from "../../componentes/base/Botao";
import { TabelaDeDados, type Coluna } from "../../componentes/base/TabelaDeDados";
import { EstadoErro, EstadoVazio } from "../../componentes/dominio/Estados";
import { SeloDeConfianca } from "../../componentes/dominio/SeloDeConfianca";

const POR_PAGINA = 100;
const num = (n: number) => n.toLocaleString("pt-BR");

interface LinhaVer { id: string; celulas: PaginaVer["linhas"][number] }

export function VerArquivo() {
  const [dados, setDados] = useState<string | null>(null);
  const [def, setDef] = useState<string | null>(null);
  const [resumo, setResumo] = useState<ResumoVer | null>(null);
  const [pagina, setPagina] = useState<PaginaVer | null>(null);

  const abrir = useMutation({
    mutationFn: ({ d, f }: { d: string; f: string | null }) => verAbrir(d, f ?? undefined),
    onSuccess: (r) => { setResumo(r); setPagina(r.primeira); },
  });
  const ir = useMutation({ mutationFn: (d: number) => verPagina(d), onSuccess: setPagina });

  async function escolher(definicao: boolean) {
    const c = await verEscolher(definicao);
    if (!c) return;
    const d = definicao ? dados : c;
    const f = definicao ? c : def;
    if (definicao) setDef(c); else setDados(c);
    if (d) abrir.mutate({ d, f });
  }

  const colunas: Coluna<LinhaVer>[] = (resumo?.colunas ?? []).map((c, i) => ({
    id: c.nome, rotulo: c.traduzida ? `${c.nome} ✓` : c.nome, larguraMinima: Math.max(90, c.tamanho * 9 + 24), numerica: c.tipo === "N",
    celula: (l) => {
      const x = l.celulas[i] ?? { valor: "", traducao: null };
      return x.traducao ? <>{x.valor} <span className="ver__traducao">— {x.traducao}</span></> : x.valor;
    },
  }));
  const inicio = pagina?.deslocamento ?? 0;
  const linhas: LinhaVer[] = (pagina?.linhas ?? []).map((celulas, i) => ({ id: String(inicio + i), celulas }));
  const total = resumo?.total ?? 0;

  return (
    <section aria-label="Ver arquivo" className="ver">
      <p>Abra um arquivo .dbc ou .dbf do DATASUS. Para ver os códigos com nome, escolha também o arquivo .def do TabWin correspondente (as tabelas .cnv devem estar na mesma pasta ou na subpasta CNV). Nada sai do computador.</p>
      <div className="ver__acoes">
        <Botao variante="primario" onPress={() => escolher(false)} carregando={abrir.isPending}>Escolher arquivo de dados</Botao>
        <Botao onPress={() => escolher(true)} isDisabled={!dados}>Escolher definição (.def)</Botao>
      </div>
      {abrir.isError && <EstadoErro mensagem={abrir.error.message} aoTentar={() => dados && abrir.mutate({ d: dados, f: def })} />}
      {!resumo && !abrir.isError && <EstadoVazio titulo="Nenhum arquivo aberto" descricao="Escolha um arquivo .dbc ou .dbf para ver os registros." />}
      {resumo && (
        <>
          <p>
            <strong>{resumo.nome}</strong> · {resumo.formato.toUpperCase()} · {num(total)} registros · {resumo.colunas.length} campos
            {resumo.definicao ? ` · definição ${resumo.definicao}` : " · sem definição (códigos sem tradução)"}
          </p>
          {resumo.definicao && <SeloDeConfianca estado="nao-confirmada" />}
          {resumo.definicao && <p className="ver__nota">A tradução segue o manual do TabWin, mas ainda não foi comparada com uma tabulação do TabWin. Campos traduzidos têm ✓ no título.</p>}
          {resumo.avisos.length > 0 && (
            <details className="ver__avisos"><summary>{resumo.avisos.length} aviso(s) sobre o DEF e as tabelas</summary>
              <ul>{resumo.avisos.map((a) => <li key={a}>{a}</li>)}</ul></details>
          )}
          {resumo.cobertura.length > 0 && (
            <details className="ver__cobertura"><summary>Cobertura da tradução por campo</summary>
              <ul>{resumo.cobertura.map((c) => (
                <li key={c.campo}><strong>{c.campo}</strong> ({c.tabela}): {num(c.traduzidos)} traduzidos, {num(c.sem_traducao)} sem tradução, {num(c.vazios)} vazios
                  {c.exemplos_sem_traducao.length > 0 && <> · sem tradução: {c.exemplos_sem_traducao.map(([k, n]) => `${k} (${num(n)})`).join(", ")}</>}
                </li>))}</ul></details>
          )}
          <TabelaDeDados rotulo="Registros do arquivo" colunas={colunas} linhas={linhas} altura={440} />
          <div className="ver__paginas">
            <Botao isDisabled={inicio === 0 || ir.isPending} onPress={() => ir.mutate(Math.max(0, inicio - POR_PAGINA))}>Anterior</Botao>
            <span className="num">{total === 0 ? "0" : `${num(inicio + 1)}–${num(Math.min(total, inicio + POR_PAGINA))}`} de {num(total)}</span>
            <Botao isDisabled={inicio + POR_PAGINA >= total || ir.isPending} onPress={() => ir.mutate(inicio + POR_PAGINA)}>Próxima</Botao>
          </div>
        </>
      )}
    </section>
  );
}
