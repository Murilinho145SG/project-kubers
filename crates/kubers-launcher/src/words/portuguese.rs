use kubers_core::{Help, Loader, Order, Topic};

use super::{Labels, Words};
use crate::keys::Act;
use crate::{Failure, Stage};

pub(crate) struct Portuguese;

const LABELS: Labels = Labels {
    library: "Biblioteca",
    discover: "Descobrir",
    accounts: "Contas",
    update: "Reiniciar para atualizar",
    get_update: "Baixar a versão nova",
    fetching_update: "Baixando a versão nova",
    installing_update: "Instalando a versão nova",
    update_later: "Feche o jogo primeiro, e espere o que está instalando",
    skins: "Skins",
    usual_skin: "Sem skin escolhida: o jogo mostra uma das dele.",
    slim_arms: "Braços finos",
    widen_arms: "Braços largos",
    wear: "Usar esta skin",
    take_off: "Tirar a skin",
    add_skin: "Adicionar arquivo",
    player_name: "Nome de um jogador",
    copy_skin: "Baixar a skin que esse jogador usa agora",
    skins_about: "No jogo, a partir do Minecraft 1.20.2. Como a conta é offline, só você vê a sua skin.",
    no_skins: "Sua galeria está vazia",
    no_skins_about: "Adicione uma imagem de skin, ou copie a de um jogador pelo nome.",
    no_account: "Criar conta",
    offline_account: "Conta offline",
    play: "Jogar",
    stop: "Fechar o jogo",
    cancel: "Cancelar",
    close: "Fechar",
    back: "Voltar",
    forward: "Avançar",
    keys: "Atalhos",
    mouse_about: "Os botões laterais do mouse voltam e avançam, e o botão direito mostra o que dá \
                  para fazer com cada coisa.",
    details: "Ver detalhes",
    copy_link: "Copiar link",
    locked: "Protegida",
    lock: "Proteger mods",
    lock_about: "Ninguém adiciona, desliga nem remove mods por engano. Modpacks já vêm assim.",
    locked_hint: "Os mods desta instância estão protegidos",
    remove_about: "Remover da instância",
    unlock: "Desbloquear mods",
    locked_about: "Os mods desta instância estão protegidos, para continuarem funcionando \
                   juntos. Você pode desbloquear quando quiser.",
    duplicate: "Duplicar",
    turn_on: "Ligar",
    turn_off: "Desligar",
    no_such_mod: "Nenhum mod com esse nome",
    no_such_mod_about: "Procure também pelo autor ou pelo nome do arquivo.",
    manage: "Gerenciar",
    your_instances: "Suas instâncias",
    new_instance: "Nova instância",
    first_instance: "Crie sua primeira instância",
    first_instance_about: "Cada instância é um Minecraft separado, com seus mods e mundos.",
    name: "Nome",
    version: "Versão do Minecraft",
    all_versions: "Mostrar todas as versões",
    create: "Criar instância",
    bring: "Trazer de outro launcher",
    bring_about: "O kubers faz uma cópia, com mods e mundos. A original continua onde está.",
    copy: "Trazer",
    copying: "Copiando…",
    mods: "Mods",
    problems: "Problemas",
    settings: "Ajustes",
    add_mods: "Adicionar mods",
    mods_folder: "Pasta de mods",
    game_folder: "Pasta do jogo",
    no_mods: "Ainda sem mods",
    remove: "Remover",
    no_problems: "Tudo certo",
    no_problems_about: "O kubers conferiu os mods e não achou nada que impeça o jogo de abrir.",
    memory: "Memória para o jogo",
    memory_about: "4 GB bastam para a maioria. Modpacks grandes pedem de 6 a 10 GB.",
    save: "Salvar",
    remove_instance: "Apagar instância",
    search: "Buscar",
    search_hint: "Nome do mod",
    packs: "Modpacks",
    pack_hint: "Nome do modpack",
    find_packs: "Escolher um modpack pronto",
    no_pack_found: "Nenhum modpack encontrado para o kubers",
    any_version: "Qualquer versão",
    any_topic: "Todas as categorias",
    any_loader: "Qualquer loader",
    hide_installed: "Esconder instalados",
    install_in: "Instalar em",
    install: "Instalar",
    installed: "Instalado",
    page: "Ver no site",
    enabled: "Em uso",
    loader: "Loader",
    author: "Autor",
    file: "Arquivo",
    downloads: "Downloads",
    installed_version: "Versão instalada",
    unknown_mod: "Este arquivo não está no Modrinth nem no CurseForge. O kubers só sabe o que o \
                  mod diz de si mesmo.",
    nothing_written: "O autor não escreveu nada sobre ele.",
    again: "Tentar de novo",
    nothing_found: "Nenhum mod encontrado para esta instância",
    by_hand: "Falta pouco",
    by_hand_about: "Os autores destes só permitem baixar pelo site do CurseForge. O kubers abre \
                    as páginas no navegador e, quando cada arquivo chega na sua pasta de \
                    downloads, põe no lugar.",
    download_all: "Baixar todos",
    downloading: "Esperando…",
    there: "Pronto",
    new_account: "Nova conta offline",
    new_account_about: "Só precisa de um nome. Serve para jogar sozinho, em rede local e em \
                        servidores que aceitam contas offline.",
    name_rules: "De 3 a 16 letras sem acento, números ou _. Seu inventário nos mundos fica \
                 ligado a este nome.",
    add: "Criar conta",
    use_it: "Usar esta",
    in_use: "Em uso",
    crashed: "O jogo fechou por causa de um erro",
    copy_report: "Copiar relatório",
    crash_reports: "Relatórios do jogo",
    play_again: "Jogar de novo",
    wait: "Carregando…",
    recent: "Jogadas por último",
    popular: "Mods populares",
    running: "Aberta",
    account_step: "Offline, só com um nome",
    instance_step: "Escolha a versão do Minecraft",
    mods_step: "Já com tudo o que eles pedem",
    no_instance_about: "Os mods ficam em uma instância, então crie uma primeiro.",
    no_mods_about: "Procure aqui, ou ponha os arquivos na pasta de mods.",
    nothing_found_about: "Tente outro nome, outros filtros ou o outro site.",
    open_kubers: "Abrir o kubers",
    quit: "Sair do kubers",
};

impl Words for Portuguese {
    fn labels(&self) -> &'static Labels {
        &LABELS
    }

    fn help(&self, help: Help) -> &'static str {
        match help {
            Help::LoadsEither => "Aceita mods de Fabric ou mods de NeoForge.",
            Help::LoadsAll => "Aceita mods de Fabric, de NeoForge e do kubers, até juntos.",
            Help::Assists(Loader::NeoForge) => "Aceita mods de NeoForge.",
            Help::LoadsFabric | Help::Assists(_) => "Aceita mods de Fabric.",
            Help::Nothing => "Sem mods: o kubers ainda não os carrega nesta versão.",
        }
    }

    fn mods(&self, count: usize) -> String {
        match count {
            0 => "sem mods".into(),
            1 => "1 mod".into(),
            _ => format!("{count} mods"),
        }
    }

    fn kinds(&self, help: Help) -> &'static str {
        match help {
            Help::LoadsAll => "Fabric, NeoForge ou kubers",
            Help::LoadsEither => "Fabric ou NeoForge",
            Help::Assists(Loader::NeoForge) => "NeoForge",
            Help::LoadsFabric | Help::Assists(_) => "Fabric",
            Help::Nothing => "Sem mods",
        }
    }

    fn count(&self, count: u64) -> String {
        match count {
            0..1_000 => count.to_string(),
            1_000..1_000_000 => format!("{} mil", count / 1_000),
            _ => format!("{} mi", count / 1_000_000),
        }
    }

    fn topic(&self, topic: Topic) -> &'static str {
        match topic {
            Topic::Performance => "Desempenho",
            Topic::Light => "Leves",
            Topic::Technology => "Tecnologia",
            Topic::Magic => "Magia",
            Topic::Adventure => "Aventura",
            Topic::Quests => "Missões",
            Topic::Combat => "Combate",
            Topic::Multiplayer => "Para vários jogadores",
            Topic::Large => "Grandes e variados",
            Topic::World => "Mundo e biomas",
            Topic::Mobs => "Criaturas",
            Topic::Storage => "Armazenamento",
            Topic::Decoration => "Decoração",
            Topic::Gear => "Equipamento",
            Topic::Food => "Comida",
            Topic::Utility => "Utilidades",
        }
    }

    fn order(&self, order: Order) -> &'static str {
        match order {
            Order::Best => "Mais relevantes",
            Order::Downloads => "Mais baixados",
            Order::Updated => "Atualizados há pouco",
            Order::Newest => "Mais novos",
        }
    }

    fn played(&self, minutes: u64) -> String {
        match minutes {
            0 => "ainda não jogada".into(),
            1..60 => format!("{minutes} min de jogo"),
            _ => format!("{} h de jogo", minutes / 60),
        }
    }

    fn has_problems(&self) -> &'static str {
        "Há problemas para resolver antes de jogar"
    }

    fn act(&self, act: Act) -> &'static str {
        match act {
            Act::Back => "Voltar (Esc também)",
            Act::Forward => "Avançar",
            Act::Library => "Ir para a biblioteca",
            Act::Discover => "Ir para Descobrir",
            Act::Skins => "Ir para as skins",
            Act::Accounts => "Ir para as contas",
            Act::Search => "Buscar",
            Act::New => "Criar uma instância",
            Act::Play => "Jogar a instância da tela",
            Act::Refresh => "Atualizar o que está na tela",
            Act::Keys => "Mostrar estes atalhos",
        }
    }

    fn copy_of(&self, name: &str) -> String {
        format!("{name} (cópia)")
    }

    fn is_copied(&self, name: &str) -> String {
        format!("A cópia de {name} está na sua biblioteca.")
    }

    fn stage(&self, stage: Stage) -> &'static str {
        match stage {
            Stage::Looking => "Preparando…",
            Stage::Java => "Baixando o Java…",
            Stage::Game => "Baixando o Minecraft…",
            Stage::Assets => "Baixando sons e idiomas…",
            Stage::Mods => "Baixando mods…",
            Stage::Playing => "O jogo está aberto",
        }
    }

    fn confirm_removal(&self, name: &str) -> String {
        format!("Apagar \"{name}\"? Os mundos, mods e capturas dela somem junto, e não há volta.")
    }

    fn play(&self, name: &str) -> String {
        format!("Jogar {name}")
    }

    fn is_open(&self, name: &str) -> String {
        format!("{name} está aberta")
    }

    fn installed(&self, name: &str) -> String {
        format!("{name} foi instalado, com o que ele precisa para funcionar.")
    }

    fn pack_is_ready(&self, name: &str) -> String {
        format!("{name} está na sua biblioteca, pronto para jogar.")
    }

    fn update_is_ready(&self, version: &str) -> String {
        format!("O kubers {version} chegou. Reinicie para usar.")
    }

    fn update_is_out(&self, version: &str) -> String {
        format!("Saiu o kubers {version}.")
    }

    fn failure(&self, failure: &Failure) -> String {
        match failure {
            Failure::NoInternet => {
                "Não consegui baixar. Confira sua internet e tente de novo.".into()
            }
            Failure::NoKey => "O CurseForge ainda não está disponível nesta cópia do kubers. \
                               Use o Modrinth."
                .into(),
            Failure::KeyRefused => "O CurseForge ainda não liberou a busca para o kubers. Por \
                                    enquanto, use o Modrinth."
                .into(),
            Failure::NoFile(name) => {
                format!("{name} não tem uma versão para o jogo desta instância.")
            }
            Failure::NoPack(name) => {
                format!("{name} não tem uma versão que o kubers consiga abrir.")
            }
            Failure::OnlyOnSite(name) => format!(
                "O autor de {name} só permite baixar pelo CurseForge, e o kubers respeita isso."
            ),
            Failure::BadName => LABELS.name_rules.into(),
            Failure::NameTaken => "Você já tem uma conta com este nome.".into(),
            Failure::NoAccount => "Crie uma conta para jogar. Só precisa de um nome.".into(),
            Failure::Locked => {
                "Os mods desta instância estão protegidos. Desbloqueie para mudar.".into()
            }
            Failure::NoSkin => {
                "Esse arquivo não é uma skin. Ela é uma imagem PNG de 64 por 64 pixels.".into()
            }
            Failure::NoPlayer(name) => format!("Não achei uma skin de {name}. Confira o nome."),
            Failure::NotUpdated => "Não deu para instalar a versão nova. Esta continua funcionando, e a nova pode ser baixada na página dela.".into(),
            Failure::Cancelled => "Cancelado.".into(),
            Failure::Other(reason) => format!("Não deu certo: {reason}"),
        }
    }
}
