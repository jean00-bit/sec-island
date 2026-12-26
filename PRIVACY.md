# Privacidade

Atualizado em 25 de dezembro de 2026.

**Resumo:** o Sec Island não tem conta, anúncio nem rastreamento, e quem o publica não recebe nada sobre você. O que o app guarda fica no seu computador.

## O que ele usa no computador

| O quê | Para quê | O que fica guardado |
|---|---|---|
| O que você copia | histórico da área de transferência | os itens, até o limite escolhido, até você apagar |
| Arquivos que o app do Claude e o Codex gravam | mostrar o uso nos anéis | nada: só os percentuais e horários são lidos, e ficam na memória |
| Links da aba Corretora | abrir seus sites | o nome e o link, até você remover |
| Notas, tarefas e lembretes | mostrar e avisar | até você apagar; lembretes, até uma semana depois |
| Links dos seus calendários | mostrar os compromissos | o link, criptografado para a sua conta do Windows |
| Programa em uso | tempo de tela, se a aba estiver ligada | nomes de apps e minutos, por até 14 dias |
| Redes Wi-Fi por perto, ao abrir a lista | mostrar e conectar | nada |
| O que está tocando | aba Música | nada |
| Arquivos na prateleira | arrastar de novo depois | só o caminho |
| Capturas de tela e papéis de parede | mostrar e usar | até você apagar |
| Itens abertos pela pesquisa | oferecer de novo | os últimos 10 |

Os arquivos do Codex contêm também as suas conversas. O Sec Island lê o fim deles para achar os limites de uso e não guarda nem envia o restante.

Tudo fica na pasta `data`, ao lado do programa. **Esses arquivos não são criptografados**, com duas exceções: os links de calendário e o que é copiado de gerenciadores de senhas. Se você lida com dados pessoais de outras pessoas, como CPF ou dados de segurados, desligue o histórico da área de transferência nas configurações.

A exportação de backup também não é criptografada: quem tiver o arquivo consegue ler.

## O que vai para a internet

| Serviço | Quando | O que recebe |
|---|---|---|
| Open-Meteo | na aba Widgets, depois de você digitar um lugar | esse lugar |
| Wallhaven, Picsum e Bing | na aba Papéis de parede, e uma vez por dia com "Diário" ligado | a seção que você está vendo |
| LRCLIB | ao tocar música com letras sincronizadas ligadas (vêm desligadas) | título e artista |
| Seu calendário (Google Agenda, Outlook, Todoist) | a cada meia hora, depois de você colar o link | um pedido daquele calendário |
| Google | quando você escolhe pesquisar na web | as palavras digitadas, pelo navegador |

Como em qualquer site, esses serviços veem o seu endereço de internet e seguem as regras de privacidade deles.

Os atalhos da aba IA e da aba Corretora abrem no seu navegador, só quando você clica.

## O que você pode fazer

- Desligar qualquer aba em **Configurações → Guias**.
- Desligar os anéis em **Configurações → IA**.
- Apagar itens em cada aba, ou a pasta `data` inteira.
