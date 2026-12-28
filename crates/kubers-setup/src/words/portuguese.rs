use kubers_core::Help;

use super::Words;
use crate::SetupError;
use crate::desk::News;

pub(crate) struct Portuguese;

impl Words for Portuguese {
    fn title(&self) -> &'static str {
        "Onde usar o kubers?"
    }

    fn intro(&self) -> &'static str {
        "Ligue em uma instância, e ele carrega os mods, confere se combinam e explica os crashes."
    }

    fn new_instance(&self) -> &'static str {
        "Nova instância"
    }

    fn name(&self) -> &'static str {
        "Nome"
    }

    fn version(&self) -> &'static str {
        "Versão do Minecraft"
    }

    fn create(&self) -> &'static str {
        "Criar instância"
    }

    fn cancel(&self) -> &'static str {
        "Cancelar"
    }

    fn mods_folder(&self) -> &'static str {
        "Pasta de mods"
    }

    fn help(&self, help: Help) -> String {
        match help {
            Help::LoadsFabric => "Carrega mods de Fabric.".into(),
            Help::LoadsEither => "Carrega mods de Fabric ou mods de NeoForge.".into(),
            Help::LoadsAll => "Carrega mods de Fabric, de NeoForge e do kubers, até juntos.".into(),
            Help::Assists(loader) => {
                format!("O {loader} carrega os mods. O kubers confere e explica os crashes.")
            }
            Help::Nothing => "O kubers ainda não carrega mods nesta versão.".into(),
        }
    }

    fn unknown_game(&self) -> &'static str {
        "O kubers não conhece o jogo ou o carregador de mods desta instância."
    }

    fn no_instances(&self, launcher: &str) -> String {
        format!("O {launcher} ainda não tem instâncias. Crie uma aqui, já com o kubers.")
    }

    fn launcher_open(&self, launcher: &str) -> String {
        format!("Feche o {launcher} para mudar algo aqui. Aberto, ele desfaria as mudanças.")
    }

    fn outdated(&self, launcher: &str) -> String {
        format!("O {launcher} está com uma versão do kubers diferente desta.")
    }

    fn update(&self) -> &'static str {
        "Usar esta versão"
    }

    fn no_launcher(&self) -> &'static str {
        "Nenhum launcher encontrado"
    }

    fn which_launchers(&self) -> &'static str {
        "O kubers funciona com o Prism Launcher, o PolyMC e o MultiMC. Instale um deles, abra uma \
         vez e procure de novo. Se o seu fica em outra pasta, diga qual é."
    }

    fn get_prism(&self) -> &'static str {
        "Baixar o Prism Launcher"
    }

    fn search_again(&self) -> &'static str {
        "Procurar de novo"
    }

    fn folder_hint(&self) -> &'static str {
        "Pasta do launcher"
    }

    fn use_folder(&self) -> &'static str {
        "Usar pasta"
    }

    fn news(&self, news: &News, launcher: &str) -> String {
        match news {
            News::TurnedOn(name) => {
                format!("O kubers está ligado em \"{name}\". Abra o {launcher} e jogue.")
            }
            News::TurnedOff(name) => {
                format!("O kubers está desligado em \"{name}\". Os mods e mundos continuam lá.")
            }
            News::Created(row) => format!(
                "\"{}\" está pronta. Ponha os mods na pasta dela, abra o {launcher} e jogue.",
                row.instance.name
            ),
            News::Updated => format!("O {launcher} agora está com esta versão do kubers."),
            News::NoLauncherThere => "Não há um launcher que o kubers conheça nessa pasta. É a \
                                      que tem dentro o arquivo prismlauncher.cfg, polymc.cfg ou \
                                      multimc.cfg."
                .into(),
            News::Failed(error) => self.error(error),
        }
    }

    fn error(&self, error: &SetupError) -> String {
        match error {
            SetupError::Read { path, source } => {
                format!("Não consegui ler {}: {source}", path.display())
            }
            SetupError::Write { path, source } => format!(
                "Não consegui gravar {}: {source}. Feche o jogo se estiver aberto e tente de novo.",
                path.display()
            ),
            SetupError::LauncherOpen(launcher) => self.launcher_open(launcher),
            SetupError::Window(reason) => reason.clone(),
        }
    }
}
