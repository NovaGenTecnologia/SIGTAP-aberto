import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { SeloDeAptidao } from "./SeloDeAptidao";

describe("SeloDeAptidao", () => {
  it("diz a aptidão da unidade em texto", () => {
    render(<SeloDeAptidao marcador="terceiro" />);
    expect(screen.getByText(/Apta por um terceiro contratado/)).toBeTruthy();
  });
  it("sem exigência cadastrada mostra um traço com texto para leitor de tela", () => {
    render(<SeloDeAptidao marcador={undefined} />);
    expect(screen.getByLabelText("Sem exigência de habilitação")).toBeTruthy();
  });
});
