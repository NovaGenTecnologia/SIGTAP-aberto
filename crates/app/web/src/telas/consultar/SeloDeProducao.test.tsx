import { render, screen } from "@testing-library/react";
import { SeloDeProducao, descricaoDoVolume } from "./SeloDeProducao";

test("com produção, mostra SIA e SIH e descreve por extenso para o leitor de tela", () => {
  render(<SeloDeProducao uf="MS" volume={{ sia: { quantidade: 1234, valor_centavos: 1 }, sih: { quantidade: 56, valor_centavos: 2 } }} />);
  expect(screen.getByText(/SIA 1\.234/)).toBeInTheDocument();
  expect(screen.getByText(/Produzido em MS nos últimos 12 meses: 1\.234 aprovados no SIA e 56 AIH no SIH/)).toBeInTheDocument();
});

test("só SIA: não inventa o SIH", () => {
  render(<SeloDeProducao uf="SP" volume={{ sia: { quantidade: 7, valor_centavos: 1 } }} />);
  expect(screen.queryByText(/SIH/)).not.toBeInTheDocument();
});

test("sem produção, um traço com nome acessível", () => {
  render(<SeloDeProducao uf="MS" volume={undefined} />);
  expect(screen.getByRole("img", { name: "Sem produção em MS nos últimos 12 meses carregados" })).toBeInTheDocument();
  expect(descricaoDoVolume("MS", {})).toMatch(/Sem produção/);
});

test("diz quantos meses entraram quando a janela tem menos de 12", () => {
  expect(descricaoDoVolume("MS", { sia: { quantidade: 5, valor_centavos: 0 } }, { sia: 11, sih: 12 })).toMatch(/5 aprovados no SIA \(11 meses\)/);
});
