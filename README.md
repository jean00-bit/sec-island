<p align="center">
  <picture>
    <source media="(prefers-color-scheme: light)" srcset="docs/marca/assinatura-fundo-claro.svg">
    <img src="docs/marca/assinatura.svg" alt="Sec Island" width="420">
  </picture>
</p>

<p align="center">
  <b>Uma ilha no topo da tela do Windows, em preto fosco.</b><br>
  Música, atalhos de trabalho, uso das IAs, lembretes em português e, se quiser, um dock no lugar da barra de tarefas.
</p>

![Sec Island aberto, com o dock](docs/pictures/desktop.png)

Baseado no [PixelPerch](https://github.com/Rover1218/PixelPerch) 1.4.0, de Rover1218 (licença MIT).

## O que o Sec Island tem de próprio

- **Uso do Claude e do Codex** em anéis, na ilha fechada e na aba IA. O anel de fora é o limite de 5 horas e o de dentro, o semanal. Ficam vermelhos a partir de 90%.
- **Aba Corretora**, para os sites do trabalho: copie o link e clique em **Colar link**.
- **Lembretes e tarefas em português.**
- **Identidade própria:** nome, marca e tema preto fosco com destaque âmbar.

![Ilha fechada, com os anéis de uso](docs/pictures/closed.png)

| IA | Corretora |
|---|---|
| ![Aba IA](docs/pictures/ai.png) | ![Aba Corretora](docs/pictures/work.png) |

![Controles rápidos](docs/pictures/controls.png)

*As imagens são desenhadas pelo próprio programa, com conteúdo inventado.*

## Abas

Música, IA, Corretora, Calendário, Tarefas, Notas, Widgets, Papéis de parede, Pesquisar, Ferramentas, Prateleira de arquivos, Gerenciador de Tarefas, Tempo de tela, Área de transferência, Notificações e Controles rápidos.

Ligue só as que usa, em **Configurações → Guias**.

## Atalhos

| Tecla | O que faz |
|---|---|
| Alt + Espaço | Pesquisar apps, configurações e arquivos |
| Ctrl + Print Screen | Captura de tela |
| Espaço, num arquivo no Explorador | Pré-visualização |
| Win + 1 a Win + 9 | Apps do dock, quando ele está ligado |

## Lembretes

Na aba Calendário, escreva o quê e quando. Enquanto você digita, o app mostra o que entendeu.

| Tipo | Exemplos |
|---|---|
| Dia | hoje, amanhã, depois de amanhã, sexta-feira, na sexta, semana que vem |
| Hora | 15h, 16h45, às 15, 8 da noite, meio-dia |
| Daqui a pouco | daqui a 10 minutos, em 2 horas |
| Data | dia 30, 12 de dezembro, 20/12 |

"8h" é sempre de manhã; "às 8" é o próximo 8 que vier. "Mês que vem" ainda não é entendido.

## Instalar

Baixe na página de [Releases](https://github.com/jean00-bit/sec-island/releases/latest) uma das opções:

- **`Sec.Island-Setup.exe`**, o instalador: você escolhe a pasta, e ele cria o atalho no menu Iniciar e a entrada para desinstalar. Não pede administrador.
- **`sec-island.exe`**, o programa avulso: coloque numa pasta sua e abra.

O programa **não é assinado**, então o Windows pode mostrar um aviso na primeira vez. O SHA-256 de cada arquivo está na página da versão.

As configurações ficam na pasta `data`, ao lado do programa. Ao desinstalar, elas só são apagadas se você pedir.

### Compilar

Você vai precisar do Windows 11, do [Rust](https://rustup.rs) e das ferramentas de C++ do Visual Studio.

```powershell
git clone https://github.com/jean00-bit/sec-island
cd sec-island
cargo build --release
```

O programa é o `target\release\sec-island.exe`. Uma cópia dele com "setup" no nome é o instalador.

## Bom saber

- Não há atualização automática: baixe a versão nova e instale na mesma pasta. As configurações continuam.
- **Notificações não funcionam** nesta versão.
- A lista de redes Wi-Fi só aparece com a Localização do Windows ligada.
- Os anéis dependem dos arquivos que o app do Claude e o Codex gravam no computador. Se o formato deles mudar, os anéis podem sumir. O número do Claude muda mais ou menos a cada 15 minutos.

## Privacidade

Sem conta, anúncio ou rastreamento. O que o app guarda e quando usa a internet está em [PRIVACY.md](PRIVACY.md).

## Licença

[MIT](LICENSE). O código é baseado no PixelPerch, e o aviso do autor original continua na licença. Os logos em `res/brands` pertencem a seus donos e servem só para indicar os serviços deles ([aviso](res/brands/LICENSE.txt)). O Sec Island não tem ligação com a Microsoft, a Apple nem com os serviços para os quais leva.
