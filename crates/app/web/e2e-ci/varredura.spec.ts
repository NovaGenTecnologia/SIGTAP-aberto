import { expect, test, type Page } from "@playwright/test";
import fs from "node:fs";
import path from "node:path";

// Abre cada tela nos três tamanhos de referência e confere: sem rolagem lateral, nada fora da janela, nenhum texto cortado.
// Dados sintéticos (SIGTAP, CNES e produção de MS inventados, com extremos: nome longo, R$ 1.200.250,00); as capturas vão para capturas-ci/ (artefato do CI). Não substitui a prova com dados reais.
const TAMANHOS = [[1920, 1080], [1366, 768], [1024, 768]] as const;
const CODIGO = "0101020400";
const TELAS: [string, string][] = [
  ["painel", "painel"],
  ...["visao-geral", "rejeicoes", "procedimentos", "fora-do-padrao", "origem-do-valor"].map((a): [string, string] => [`producao-${a}`, `painel/producao/${a}`]),
  ["producao-procedimentos-sih", "painel/producao/procedimentos/sih"],
  ...["habilitacoes", "servicos", "leitos", "equipamentos", "profissionais", "terceiros"].map((a): [string, string] => [`cadastro-${a}`, `painel/cadastro/${a}`]),
  ...["risco", "oportunidade", "ordem"].map((a): [string, string] => [`aptidao-${a}`, `painel/aptidao/${a}`]),
  ["consultar", "consultar"], ["consultar-resultados", "consultar/q/consulta"], ["ficha-resumo", `consultar/${CODIGO}`],
  ["ficha-exigencias", `consultar/${CODIGO}/exigencias`], ["ficha-historico", `consultar/${CODIGO}/historico`], ["ficha-rede", `consultar/${CODIGO}/rede`],
  ["mudancas", "mudancas"], ["simular", "simular"], ["conferir", "conferir"], ["dados", "dados"],
];
// Defeitos já vistos que esta varredura achou e ainda não foram corrigidos (a 1024 a tabela passa da janela e rola dentro do quadro).
// `test.fail`: o teste passa enquanto o defeito existir e reprova quando for corrigido, para tirar a linha daqui.
const CONHECIDOS = new Set(["producao-procedimentos|1024", "mudancas|1024"]);
const PASTA = path.resolve(import.meta.dirname, "..", "capturas-ci");

/** Elementos com texto que não cabem: cortados por overflow oculto, ou fora da janela à direita. */
async function problemas(page: Page): Promise<string[]> {
  return page.evaluate(() => {
    const achados: string[] = [];
    const larguraJanela = document.documentElement.clientWidth;
    if (document.documentElement.scrollWidth > larguraJanela) achados.push(`rolagem lateral da página (${document.documentElement.scrollWidth} > ${larguraJanela})`);
    for (const e of Array.from(document.querySelectorAll<HTMLElement>("#conteudo *"))) {
      const tem = Array.from(e.childNodes).some((n) => n.nodeType === 3 && (n.textContent ?? "").trim());
      if (!tem) continue;
      const r = e.getBoundingClientRect();
      if (r.width <= 2 || r.height <= 2) continue; // vazio ou só para leitor de tela
      const cs = getComputedStyle(e);
      const rotulo = `${e.tagName.toLowerCase()}.${String(e.className).split(" ")[0]} "${(e.textContent ?? "").trim().slice(0, 40)}"`;
      if (e.closest(".ficha__trilha")) continue; // trilha de navegação: reticências por desenho (o nome inteiro está na árvore)
      const corta = (v: string) => v === "hidden" || v === "clip";
      if (corta(cs.overflowX) && e.scrollWidth > e.clientWidth + 1) achados.push(`texto cortado (${cs.textOverflow === "ellipsis" ? "reticências" : "corte"}): ${rotulo}`);
      if (corta(cs.overflowY) && e.scrollHeight > e.clientHeight + 1 && cs.display !== "-webkit-box") achados.push(`texto cortado na altura: ${rotulo}`);
      if (r.right > larguraJanela + 1 && !e.closest("[role=grid], [data-rolagem]")) achados.push(`fora da janela: ${rotulo}`);
    }
    return Array.from(new Set(achados)).slice(0, 15);
  });
}

fs.mkdirSync(PASTA, { recursive: true });
for (const [w, h] of TAMANHOS) {
  for (const [nome, rota] of TELAS) {
    test(`${nome} em ${w}x${h}`, async ({ page }) => {
      if (CONHECIDOS.has(`${nome}|${w}`)) test.fail();
      await page.setViewportSize({ width: w, height: h });
      const erros: string[] = [];
      page.on("pageerror", (e) => erros.push(e.message));
      await page.goto(`/#/${rota}`);
      await expect(page.locator("#conteudo > *").first()).toBeVisible({ timeout: 20_000 });
      await page.waitForTimeout(500);
      await page.screenshot({ path: path.join(PASTA, `${nome}-${w}.png`) });
      expect(erros).toEqual([]);
      // Tela em erro ("Tentar de novo") não vale como tela aberta: o banco sintético tem de dar conta de tudo.
      expect(await page.getByRole("button", { name: "Tentar de novo" }).count(), "a tela mostrou erro").toBe(0);
      expect(await problemas(page)).toEqual([]);
    });
  }
}
