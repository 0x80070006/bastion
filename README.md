<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/banner-dark.svg">
    <img src=".github/assets/banner-light.svg" alt="Bastion" width="100%">
  </picture>
</p>

<p align="center">
  <b>Localisez, faites sonner, verrouillez ou effacez votre téléphone depuis votre PC.</b><br>
  Chiffré et signé de bout en bout · relay auto-hébergé · sans Google ni télémétrie
</p>

<p align="center">
  <a href="https://github.com/0x80070006/bastion/releases"><img alt="version" src="https://img.shields.io/github/v/release/0x80070006/bastion?include_prereleases&style=flat-square&label=version&color=F5B23D&labelColor=1B2130"></a>
  <img alt="Android 10+ · Windows" src="https://img.shields.io/badge/Android%2010%2B%20%C2%B7%20Windows-1B2130?style=flat-square">
  <img alt="licence GPL-3.0" src="https://img.shields.io/badge/licence-GPL--3.0-1B2130?style=flat-square">
  <a href="https://github.com/0x80070006/bastion/actions/workflows/ci.yml"><img alt="CI" src="https://img.shields.io/github/actions/workflow/status/0x80070006/bastion/ci.yml?branch=main&style=flat-square&label=CI&labelColor=1B2130"></a>
</p>

<p align="center">
  <a href="#installation">Installation</a> ·
  <a href="#permissions-et-données">Permissions</a> ·
  <a href="#fonctionnement">Fonctionnement</a> ·
  <a href="#limites">Limites</a>
</p>

<table align="center">
  <tr>
    <td align="center"><img src="assets/screenshots/desktop-console.png" alt="Console Bastion sur PC : tableau de bord, carte et contrôle à distance" width="520"></td>
    <td align="center"><img src="assets/screenshots/phone-health.png" alt="Écran Santé de la protection sur le téléphone" width="220"></td>
  </tr>
  <tr>
    <td align="center"><sub>Console PC : carte, contrôle à distance, caméra et interphone</sub></td>
    <td align="center"><sub>Téléphone : état de la protection</sub></td>
  </tr>
</table>
<p align="center"><sub>Captures générées à partir des styles de l'application, sans donnée réelle.</sub></p>

## Pourquoi Bastion

Les services « Localiser mon appareil » passent par Google, et GrapheneOS n'en a pas. Bastion
les remplace par une application Android, une console Windows et un relay que vous hébergez.
Le relay ne voit que des blobs chiffrés : ni Google Play Services, ni Firebase, ni compte cloud.

## Fonctionnalités

| | |
|---|---|
| **Localiser et suivre** | Position à la demande ou en continu, trace sur carte, historique. |
| **Faire sonner** | Alarme forte et flash, même en mode silencieux. |
| **Verrouiller et effacer** | Via l'administrateur d'appareil, contresignés par une clé privilégiée. Double confirmation et délai pour l'effacement. |
| **Mode perdu** | Message plein écran au-dessus de l'écran verrouillé, annonce vocale et sirène. |
| **Caméra, micro, interphone** | Flux chiffrés en direct, interphone deux voies. Indicateur système toujours visible. |
| **Contrôle à distance** | Recopie de l'écran, toucher, balayage, texte et navigation depuis le PC. |

Et aussi : service en arrière-plan qui garde la liaison avec le téléphone, photo anti-intrusion après plusieurs échecs de déverrouillage, géorepérage avec
alertes d'entrée et de sortie, détection de changement de SIM, balises envoyées avant extinction
ou batterie faible, rotation automatique des clés, contacts, appels et SMS depuis le PC.

## Installation

Les binaires sont sur la [page des releases](https://github.com/0x80070006/bastion/releases).

### PC (Windows)

| Fichier | Pour qui | Comportement |
|---|---|---|
| `Bastion_x.y.z_x64-setup.exe` | Installation rapide | Installeur NSIS, pour l'utilisateur courant. |
| `Bastion_x.y.z_x64_en-US.msi` | Installation classique | Choix du dossier (défaut `C:\Program Files\Bastion`), raccourci bureau proposé, toute la machine (élévation requise). |

Au premier lancement, choisissez un **mot de passe maître** (12 caractères minimum,
irrécupérable) et le relay intégré ou un relay distant. Autorisez Bastion sur les réseaux
privés si Windows le demande.

Bastion démarre ensuite avec Windows, caché dans la zone de notification : le relay reste
joignable par le téléphone même fenêtre fermée ou après un redémarrage. L'infobulle de l'icône
indique l'état de la liaison. Désactivable dans *Réglages › Démarrer avec Windows, en arrière-plan*.

### Téléphone (Android 10+ / GrapheneOS)

1. Installez `Bastion-x.y.z.apk` (autorisez les sources inconnues une fois).
2. Touchez **Appairer** et scannez le QR affiché par le PC (*Tableau de bord › Ajouter un téléphone*), ou ouvrez le lien `bastion://pair…`.
3. Comparez le code à 6 chiffres sur les deux écrans et confirmez des deux côtés.
4. Corrigez chaque ligne de l'écran **Santé** : localisation « Toujours », administrateur d'appareil, exemption batterie, notifications.
5. Pour le contrôle à distance uniquement : activez *Réglages › Accessibilité › Contrôle à distance Bastion*.

### Relay

Le relay intégré au PC suffit quand le téléphone peut joindre le PC (même réseau ou
redirection de port). Pour une protection partout, déployez `bastion-relay` sur un serveur :

```bash
BASTION_RELAY_LISTEN=0.0.0.0:8443 BASTION_RELAY_DATA=/var/lib/bastion bastion-relay
bastion-relay pin           # empreinte TLS à saisir dans le PC
bastion-relay admin-token   # jeton à usage unique pour enregistrer le PC
```

## Permissions et données

Chaque permission est demandée au moment où elle sert, depuis l'écran Santé. Les plus sensibles
sont facultatives :

| Permission | Pourquoi | Obligatoire |
|---|---|---|
| Localisation (premier plan et arrière-plan) | Position, suivi, géorepérage | Recommandée |
| Administrateur d'appareil | Verrouillage, effacement, échecs de déverrouillage | Recommandée |
| `CAMERA`, `RECORD_AUDIO` | QR d'appairage, photo anti-intrusion, flux en direct | À la première utilisation |
| Service d'accessibilité | Contrôle à distance | Non |
| `READ_CONTACTS`, `CALL_PHONE`, `READ_PHONE_STATE` | Contacts et appels depuis le PC | Non |

Le répertoire est lu à la demande et jamais stocké sur le PC. Rien ne sort ailleurs que vers
votre relay, et le relay ne peut pas lire ce qu'il transporte. Liste complète :
[PERMISSIONS.md](docs/PERMISSIONS.md).

## Fonctionnement

```mermaid
flowchart LR
  P["Téléphone<br/>Kotlin · Compose"] <-- "chiffré, signé" --> R[("Relay<br/>Rust · axum · TLS 1.3 épinglé")]
  D["Console PC<br/>Tauri · Svelte · Rust"] <-- "chiffré, signé" --> R
```

| Composant | Dossier | Pile |
|---|---|---|
| Bastion Mobile | [`mobile/`](mobile) | Kotlin, Jetpack Compose, Hilt |
| Bastion Desktop | [`desktop/`](desktop) | Tauri 2, Svelte 5, Rust |
| Bastion Relay | [`relay/`](relay) | Rust, axum, TLS 1.3 épinglé |
| Protocole | [`protocol/`](protocol) | Protobuf v1 et vecteurs d'interopérabilité |

Documentation : [architecture](docs/ARCHITECTURE.md) · [protocole](docs/PROTOCOL.md) ·
[modèle de menaces](docs/THREAT_MODEL.md) · [décisions](docs/DECISIONS.md) ·
[limites](docs/LIMITATIONS.md)

## Limites

Bastion n'est ni root ni Device Owner, et ne contourne jamais l'écran de verrouillage. Le
contrôle à distance pilote un téléphone déverrouillé ou réveillable, et la saisie s'arrête au
code PIN. La recopie d'écran tourne à environ 1 image par seconde (limite d'Android). Toute
capture (photo, caméra, micro, écran) laisse l'indicateur système visible. Détail complet :
[LIMITATIONS.md](docs/LIMITATIONS.md).

## Développement

<details>
<summary>Prérequis, build et tests</summary>

Prérequis : Node ≥ 22 et pnpm 10, Rust stable (plus MSVC Build Tools sous Windows,
`libwebkit2gtk-4.1-dev` sous Linux), Android SDK plateforme 37. Le JDK 21 de Gradle est
provisionné automatiquement.

```bash
pnpm install && pnpm proto:lint && pnpm gen:check
cargo test --workspace && cargo clippy --workspace --all-targets -- -D warnings
pnpm --dir desktop test && pnpm --dir desktop tauri build          # nsis + msi
cd mobile && ./gradlew ktlintCheck detekt lintDebug test assembleRelease
```

Signature de l'APK release : `~/.bastion-signing/signing.properties` (`storeFile`,
`storePassword`, `keyAlias`, `keyPassword`) ou variable `BASTION_SIGNING_PROPERTIES`. Sans ce
fichier, l'APK release n'est pas signé.

Test de bout en bout avec un téléphone ou un émulateur :

```bash
cargo run -p bastion-desktop --example e2e_controller -- https://<ip-du-pc>:8443
```

Il couvre l'appairage, le SAS, l'état, la localisation, la sonnerie, le verrouillage
contresigné, la photo, la caméra, l'audio, le géorepérage et le contrôle à distance.

</details>

## Signaler un problème

Ouvrez une [issue](https://github.com/0x80070006/bastion/issues) avec la version de l'app et de
la console, le modèle du téléphone et la version d'Android ou de GrapheneOS.

## Licences

Applications, crates partagées et protocole : [GPL-3.0-or-later](LICENSE).
Relay : [AGPL-3.0-or-later](relay/LICENSE). Nom de code provisoire, défini dans
[`branding/product.json`](branding/product.json).
