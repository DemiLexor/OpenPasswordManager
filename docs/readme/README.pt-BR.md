<p align="center">
  <a href="../../README.md">English</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.ko.md">한국어</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.it.md">Italiano</a> ·
  <b>Português (Brasil)</b> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.uk.md">Українська</a> ·
  <a href="README.pl.md">Polski</a> ·
  <a href="README.nl.md">Nederlands</a> ·
  <a href="README.tr.md">Türkçe</a> ·
  <a href="README.ar.md">العربية</a> ·
  <a href="README.fa.md">فارسی</a> ·
  <a href="README.hi.md">हिंदी</a> ·
  <a href="README.id.md">Bahasa Indonesia</a> ·
  <a href="README.vi.md">Tiếng Việt</a> ·
  <a href="README.th.md">ไทย</a> ·
  <a href="README.sv.md">Svenska</a> ·
  <a href="README.he.md">עברית</a>
</p>

<img alt="OpenPassword: um gerenciador de senhas local e de código aberto" src="../brand/banner.png" width="100%">

<p align="center">
  <b>Suas senhas, no seu computador. Criptografadas, de código aberto, sem conta e sem assinatura.</b><br>
  Senhas, códigos de uso único, chaves de acesso, cartões, notas e chaves SSH em um só cofre que nunca sai do seu PC, a menos que você queira.<br>
  Escrito em Rust. Preenche formulários no navegador, desbloqueia com o Windows Hello e compartilha com segurança com sua família ou equipe.
</p>

<p align="center"><sub>Desenvolvido por <b>CloudBird Technologies</b> · mantido por <a href="https://github.com/DemiLexor">DemiLexor</a></sub></p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>2 segredos</h3>senha mestra + Secret Key de 128 bits<br><sub>um arquivo de cofre roubado não serve para nada sem os dois</sub></td>
    <td align="center" width="25%"><h3>100%</h3>criptografado no disco<br><sub>inclusive títulos, URLs, tags e nomes dos cofres</sub></td>
    <td align="center" width="25%"><h3>0</h3>servidores ou contas necessários<br><sub>a sincronização tem criptografia de ponta a ponta</sub></td>
    <td align="center" width="25%"><h3>90</h3>testes de ponta a ponta<br><sub>no Chrome de verdade e em terminais de verdade</sub></td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest"><img alt="Versão mais recente" src="https://img.shields.io/github/v/release/DemiLexor/OpenPasswordManager?label=download&labelColor=232326&color=0a6cff"></a>
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/DemiLexor/OpenPasswordManager/total?labelColor=232326&color=3d3d44"></a>
  <img alt="Windows 10 e 11, x64" src="https://img.shields.io/badge/Windows_10_|_11-x64-3d3d44?labelColor=232326">
  <img alt="Escrito em Rust" src="https://img.shields.io/badge/written_in-Rust-3d3d44?labelColor=232326&logo=rust&logoColor=white">
  <a href="../../LICENSE"><img alt="Licença MIT" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

<p align="center">
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-Setup-x64.exe"><img alt="Baixar para Windows (x64)" src="https://img.shields.io/badge/Download_for_Windows-0A6CFF?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-x64.msi"><img alt="Pacote MSI" src="https://img.shields.io/badge/MSI_package-232326?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="https://chromewebstore.google.com/detail/gdfhhgijdnbjbjgjjidbamhiehiedhnj"><img alt="Extensão para Chrome" src="https://img.shields.io/badge/Chrome_extension-232326?style=for-the-badge&logo=googlechrome&logoColor=white"></a>
  <a href="#build-from-source"><img alt="Compilar a partir do código-fonte" src="https://img.shields.io/badge/Build_from_source-232326?style=for-the-badge&logo=rust&logoColor=white"></a>
  <br>
  <sub>Um instalador para Windows 10 e 11, sem precisar de direitos de administrador. O MSI é para departamentos de TI que distribuem software.<br>A extensão para Chrome funciona no Chrome, Edge, Brave e outros navegadores Chromium; a página dela na loja está em análise pelo Google.</sub>
</p>

> [!NOTE]
> **O aplicativo está disponível em inglês e espanhol** (Settings › General › Language); esta página está disponível em 24 idiomas.
> Na primeira vez, o Windows SmartScreen pode dizer "O Windows protegeu o computador", porque o aplicativo ainda não tem assinatura digital: clique em
> **Mais informações** e depois em **Executar assim mesmo**.

## Novidades da versão 0.2.0

- **A extensão de navegador está a caminho da [Chrome Web Store](https://chromewebstore.google.com/detail/gdfhhgijdnbjbjgjjidbamhiehiedhnj)** (em análise pelo Google), com um visual novo e o ícone do OpenPassword em todo lugar.
- **Gerador de senhas na extensão**: senha aleatória ou PIN, comprimento, números e símbolos, uma barra de força e **Fill** (Preencher) para colocá-la direto na página.
- **Também preenche campos isolados de e-mail e nome de usuário**: a primeira etapa de um login, páginas de redefinição de senha e campos identificados só pelo rótulo.
- **Salva contas novas em sites modernos** que fazem cadastro ou login com JavaScript; uma senha alterada oferece **Update** (Atualizar) ou **Save as new** (Salvar como nova).
- **"Entrar com Google, Facebook, Apple, Microsoft, GitHub…"**: o OpenPassword lembra os sites em que você usa esse recurso e pressiona esse botão por você.
- Uma seção **About** (Sobre) nas configurações, e a CloudBird Technologies como editora.

A 0.1.0 foi a primeira versão pública: um cofre criptografado no seu PC, Windows Hello, compartilhamento e grupos, Watchtower, Modo Viagem, ferramentas para desenvolvedores e importação do 1Password, Bitwarden, navegadores, KeePass e LastPass.

A lista completa está em [CHANGELOG.md](../../CHANGELOG.md).

## Capturas de tela

| | |
|---|---|
| ![Janela principal](../screenshots/main.png) **Todos os seus itens** com busca, favoritos e tags | ![Modo escuro](../screenshots/dark.png) **Modo escuro**, códigos de uso único e chaves de acesso |
| ![Watchtower](../screenshots/watchtower.png) **Watchtower**: pontuação de segurança e detecção de vazamentos | ![Compartilhamento](../screenshots/sharing.png) **Compartilhamento**: contatos e grupos de família ou trabalho |
| ![Novo item](../screenshots/new-item.png) **Novo item** com o gerador de senhas | ![Configurações](../screenshots/settings.png) **Configurações**: segurança, sincronização, navegador, desenvolvedor |
| ![Desbloqueio](../screenshots/unlock.png) **Desbloqueio** com a senha mestra ou o Windows Hello | ![PassEncrypt](../screenshots/passencrypt.png) **PassEncrypt**: hashes e criptografia para desenvolvedores |

## Extensão de navegador

A extensão do OpenPassword preenche seus logins, chaves de acesso e códigos de uso único no **Chrome, Edge, Brave** e outros navegadores Chromium, e salva os novos. Ela funciona junto com o aplicativo de desktop: seu cofre nunca sai do seu PC.

| | |
|---|---|
| ![Entrar com um clique](../chrome-web-store/images/en/1-autofill.png) **Um clique para entrar**: o botão do OpenPassword aparece dentro dos campos de login | ![Gerador de senhas](../chrome-web-store/images/en/2-generator.png) **Senhas fortes** com o gerador na barra de ferramentas |
| ![Chaves de acesso](../chrome-web-store/images/en/3-passkeys.png) **Chaves de acesso**: crie-as e entre sem senha | ![Pop-up da barra de ferramentas](../chrome-web-store/images/en/4-popup.png) **Os logins deste site** na barra de ferramentas: preencher ou copiar |
| ![Aviso para salvar](../chrome-web-store/images/en/5-private.png) **Salva logins novos** quando você concorda, e atualiza senhas alteradas | |

<a id="install-and-connect-it"></a>

### Instalar e conectar

1. Instale o [aplicativo OpenPassword](https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-Setup-x64.exe) e crie seu cofre.
2. No aplicativo, abra **Settings › Browser extension** (Configurações › Extensão de navegador) e ative **Chrome and Edge integration** (integração com Chrome e Edge).
3. Adicione a extensão pela **[Chrome Web Store](https://chromewebstore.google.com/detail/gdfhhgijdnbjbjgjjidbamhiehiedhnj)**. O Edge e o Brave também podem instalá-la de lá.
   Até o Google terminar a análise, use a cópia que vem com o aplicativo: pressione **Open folder** (Abrir pasta) nessa mesma página de configurações, acesse `chrome://extensions`, ative o **Modo do desenvolvedor**, escolha **Carregar sem compactação** e selecione a pasta.
4. Clique no ícone do OpenPassword na barra de ferramentas (fixe-o com o ícone de quebra-cabeça) e pressione **Connect** (Conectar). O aplicativo mostra um código: se for igual nos dois, pressione **Allow** (Permitir) no aplicativo.

Pronto. O ícone mostra quantos logins você tem para o site em que está, ou um cadeado 🔒 enquanto o aplicativo estiver bloqueado.

### Como usar

- **Preencher um login:** clique em um campo de nome de usuário, e-mail ou senha e pressione o botão do OpenPassword dentro dele, ou pressione <kbd>Alt</kbd>+<kbd>↓</kbd>, e escolha a conta. <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>L</kbd> preenche a melhor correspondência na hora.
- **Códigos de dois fatores:** em um campo de código de uso único, o menu preenche o código atual; quando você preenche um login, o código também é preenchido se a página pedir.
- **Contas novas:** em um formulário de cadastro, o menu sugere uma senha forte. Quando você envia um formulário com uma senha nova ou alterada, o OpenPassword pergunta **Save** (Salvar), **Update** (Atualizar) ou **Save as new** (Salvar como nova).
- **"Entrar com Google/Facebook/…":** depois que você usa esse recurso em um site, o OpenPassword oferece lembrá-lo. Na próxima vez, o menu mostra *Sign in with Google* e pressiona o botão do site por você.
- **Chaves de acesso:** quando um site pede para criar ou usar uma chave de acesso, o OpenPassword oferece salvá-la no seu cofre ou fazer seu login com ela. *Use another method* (Usar outro método) passa o controle ao navegador.
- **Pop-up da barra de ferramentas:** os logins deste site (preencher, copiar nome de usuário, senha ou código 2FA) e o gerador de senhas. Os segredos copiados são apagados da área de transferência automaticamente.

### Como funciona

```
 web page ──► extension (content script) ──► extension (service worker) ══► OpenPassword app ──► encrypted vault
                 closed shadow root            Chrome native messaging        on the same PC
                 trusted clicks only           end-to-end encrypted, paired
```

- A extensão **não tem senhas próprias** e não conversa com **nenhum servidor**. Ela pede ao aplicativo no seu PC, por meio do Chrome native messaging, por um canal com criptografia de ponta a ponta e pareado com o código que você confirmou.
- Os logins só são oferecidos no site ao qual pertencem (mesmo domínio registrável; logins `https` nunca em `http`). O endereço do site vem do navegador, nunca da página, e o aplicativo o verifica de novo.
- Nada é preenchido quando uma página carrega: só depois do seu clique, do atalho ou do pop-up. Os botões dela ficam em uma shadow root fechada que as páginas não conseguem ler nem clicar.
- Revogue um navegador a qualquer momento em **Settings › Browser extension**.

Os detalhes estão em [docs/SECURITY.md](../SECURITY.md) e [PRIVACY.md](../../PRIVACY.md).

## O que ele faz

- **Cofre.** Itens de todos os tipos, campos personalizados, tags, favoritos, arquivo, histórico de senhas, anexos de até 25 MB, vários cofres e um backup diário criptografado que também pode ser espelhado em uma segunda unidade.
- **Navegador.** Um menu dentro dos campos de login, preenchimento pelo teclado (<kbd>Alt</kbd>+<kbd>↓</kbd>), avisos para salvar e atualizar, logins em duas etapas, um gerador para formulários de cadastro, códigos de uso único, chaves de acesso e um selo com os logins do site atual. Ele só conversa com o aplicativo no seu próprio PC.
- **Desbloqueio.** Senha mestra mais Secret Key, Windows Hello, bloqueio automático por inatividade, com <kbd>Win</kbd>+<kbd>L</kbd>, ao entrar em suspensão e (opcionalmente) ao minimizar. Os segredos copiados ficam fora do histórico da área de transferência e são apagados automaticamente.
- **Compartilhamento.** Cartões de contato com um código de segurança para comparar pessoalmente, pacotes `.opshare` que podem expirar e grupos com membros "pode editar" e "somente leitura". Remover alguém troca a chave do grupo.
- **Sincronização.** Entre seus dispositivos na mesma rede, com criptografia de ponta a ponta e sem nenhum servidor; recuperação a partir de qualquer dispositivo sincronizado.
- **Watchtower.** Uma pontuação de segurança, verificações de vazamentos que nunca enviam suas senhas, sites comprometidos, cobertura de 2FA e chaves de acesso e uma verificação diária opcional.
- **Modo Viagem.** Marque os cofres que podem viajar com segurança; os demais saem do PC até você voltar.
- **Desenvolvedores.** Agente SSH (as chaves nunca saem do cofre e cada terminal é aprovado no aplicativo), `opw read`, `opw run`, `opw inject`, referências `op://` do 1Password e PassEncrypt (bcrypt, Argon2id, SHA, HMAC, AES).

<details>
<summary><b>Ferramentas para desenvolvedores em 30 segundos</b></summary>

Ative-as em **Settings › Developer** (Configurações › Desenvolvedor). Na primeira vez que um terminal pedir um segredo, o OpenPassword pedirá que você o autorize.

```powershell
opw read "opw://Personal/GitHub/password"
opw run --env-file .env -- npm start       # .env: DB_PASSWORD=opw://Work/Database/password
opw inject -i config.tpl -o config.yml     # {{ opw://Work/API/token }}
opw item list --vault Personal
ssh -T git@github.com                       # signed by the key stored in your vault
```

</details>

## Segurança

- O **Argon2id** (256 MiB) transforma sua senha mestra e a **Secret Key** (chave secreta) na chave que abre sua conta; a Secret Key é criada no seu PC e guardada no Gerenciador de Credenciais do Windows e no seu Emergency Kit (kit de emergência) para imprimir.
- Cada registro é criptografado com **XChaCha20-Poly1305** e vinculado ao seu lugar, para que registros não possam ser trocados ou revertidos sem que se perceba; um manifesto de integridade detecta arquivos editados fora do aplicativo.
- A janela roda sob uma Content-Security-Policy rígida, sem acesso à rede e sem acesso a arquivos; as chaves são apagadas da memória quando o cofre é bloqueado.
- Compartilhamento, grupos e sincronização têm **criptografia de ponta a ponta** e são assinados. Quem armazena os arquivos (uma pasta na nuvem, sua rede) só vê texto cifrado.

O projeto completo, incluindo aquilo contra o que o OpenPassword não consegue proteger você, está em [docs/SECURITY.md](../SECURITY.md).

## Instalação

**Instalador:** baixe o [OpenPassword-Setup-x64.exe](https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-Setup-x64.exe) e execute-o. Ele é instalado só para o seu usuário, por isso não pede direitos de administrador, e adiciona o OpenPassword ao menu Iniciar. Desinstale-o em **Configurações → Aplicativos** como qualquer outro aplicativo. Para implantações em empresas, também há um [pacote MSI](https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-x64.msi).

Na primeira vez que você o abrir, o OpenPassword cria seu cofre e sua **Secret Key**. Imprima ou salve o Emergency Kit: sem a senha mestra e a Secret Key ninguém, nem mesmo você, consegue abrir o cofre.

**Extensão de navegador:** veja [Instalar e conectar](#install-and-connect-it): [Chrome Web Store](https://chromewebstore.google.com/detail/gdfhhgijdnbjbjgjjidbamhiehiedhnj), ou a cópia que vem com o aplicativo.

É necessário o Windows 10 ou 11 (64 bits) com o runtime WebView2, que ambos já incluem. O cofre fica em `%LOCALAPPDATA%\com.cloudbird.openpassword`.

<a id="build-from-source"></a>

### Compilar a partir do código-fonte

Você precisa do [Rust](https://rustup.rs) (stable), do [Node.js](https://nodejs.org) 20 ou mais recente e das ferramentas de compilação C++ do Visual Studio.

```
git clone https://github.com/DemiLexor/OpenPasswordManager
cd OpenPasswordManager
cargo test --workspace                 # core, app and CLI tests
cd apps/desktop
npm install
npx tauri dev                          # run the app with hot reload
npm run release                        # → target\release\bundle\ (NSIS installer and MSI, with opw.exe)
```

Os testes de navegador controlam um Chrome de verdade contra uma cópia de teste do aplicativo: veja [tools/extension-e2e](../../tools/extension-e2e/README.md).

<details>
<summary><b>Estrutura do projeto</b></summary>

| Pasta | O que tem nela |
|---|---|
| `crates/op-core` | Criptografia, o arquivo do cofre, registros de sincronização, compartilhamento, grupos, Modo Viagem, chaves de acesso, SSH, importações, TOTP e o gerador, com testes |
| `crates/op-1password` | Importação direta de uma conta do 1Password |
| `apps/desktop/src-tauri` | A parte em Rust do aplicativo: comandos, Windows Hello, chaveiro, área de transferência, bloqueio automático, sincronização via LAN, ponte com o navegador, agente SSH, servidor da CLI |
| `apps/desktop/src` | A interface (React + TypeScript) |
| `apps/extension` | A extensão para Chrome/Edge (Manifest V3, JavaScript puro, sem etapa de build) |
| `apps/cli` | A ferramenta de linha de comando `opw` |
| `tools` | Testes de ponta a ponta do navegador e das ferramentas para desenvolvedores, e um exportador para o antigo servidor do OpenPassword |

</details>

## Roadmap

- [ ] Sincronização por uma pasta na nuvem entre seus próprios dispositivos
- [ ] Servidor de sincronização auto-hospedado de conhecimento zero
- [ ] Aplicativos para Android e iOS
- [x] Extensão na Chrome Web Store (em análise)
- [ ] Edge Add-ons e Firefox
- [ ] Versões para macOS e Linux
- [ ] Acesso de emergência
- [ ] Versões com assinatura digital e atualizações automáticas

## Como contribuir

Relatos de bugs, ideias e pull requests são bem-vindos: veja [CONTRIBUTING.md](../../CONTRIBUTING.md). Por favor, relate problemas de segurança de forma privada, como descrito em [SECURITY.md](../../SECURITY.md).

## Privacidade

O OpenPassword não tem telemetria nem conta. Ele só se conecta à internet para o que você pode ver e desativar: ícones de sites, a verificação de senhas vazadas (só os 5 primeiros caracteres de um hash saem do seu PC), a lista pública de sites que sofreram vazamentos e, se você ativar, a verificação de e-mails expostos. Veja a [política de privacidade](../../PRIVACY.md).

## Licença

[MIT](../../LICENSE) © DemiLexor · desenvolvido por CloudBird Technologies. O nome, o logotipo e o ícone do OpenPassword estão em [`docs/brand/`](../brand).
