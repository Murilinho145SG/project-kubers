use kubers_version::Placement;

use crate::phrases::Phrases;

pub(crate) struct Portuguese;

impl Phrases for Portuguese {
    fn mods(&self, count: usize) -> String {
        if count == 1 {
            "1 mod".into()
        } else {
            format!("{count} mods")
        }
    }
    fn verdict(&self, problems: usize) -> String {
        match problems {
            0 => "✓ Nenhum problema encontrado nas dependências dos mods.".into(),
            1 => "O jogo não vai abrir por causa de 1 problema:".into(),
            _ => format!("O jogo não vai abrir por causa de {problems} problemas:"),
        }
    }
    fn warnings_heading(&self) -> &'static str {
        "Avisos (não impedem o jogo de abrir):"
    }

    fn missing(&self, id: &str) -> String {
        format!("Falta instalar o mod \"{id}\"")
    }
    fn wrong_version(&self, name: &str, version: &str, placement: Placement) -> String {
        match placement {
            Placement::TooOld => format!("{name} está desatualizado (versão {version})"),
            Placement::TooNew => {
                format!("{name} está novo demais para outros mods (versão {version})")
            }
            _ => format!("{name} está em uma versão que outros mods não aceitam ({version})"),
        }
    }
    fn wrong_platform(&self, count: usize, platform: &str, version: &str) -> String {
        if count == 1 {
            format!("1 mod não funciona no {platform} {version}")
        } else {
            format!("{count} mods não funcionam no {platform} {version}")
        }
    }
    fn incompatible(&self, by: &str, with: &str) -> String {
        format!("{by} não funciona junto com {with}")
    }
    fn foreign(&self, file: &str, loaders: &str) -> String {
        format!("{file} é um mod de {loaders}")
    }
    fn unreadable(&self, file: &str) -> String {
        format!("{file} está corrompido")
    }

    fn asks(&self, name: &str, versions: &str) -> String {
        format!("{name} precisa de: {versions}")
    }
    fn needed_by(&self, names: &str) -> String {
        format!("Faz falta para: {names}")
    }
    fn and_more(&self, count: usize) -> String {
        format!("e mais {count}")
    }
    fn blocked(&self, count: usize) -> String {
        if count == 1 {
            "Outro mod não carrega só por causa disso.".into()
        } else {
            format!("Outros {count} mods não carregam só por causa disso.")
        }
    }
    fn file(&self, file: &str) -> String {
        format!("Arquivo: {file}")
    }
    fn inside(&self, file: &str) -> String {
        format!("{file} (vem dentro dele)")
    }
    fn reason(&self, reason: &str) -> String {
        format!("Motivo, segundo o autor: {reason}")
    }
    fn detail(&self, detail: &str) -> String {
        format!("Detalhe técnico: {detail}")
    }

    fn install(&self, id: &str, versions: &str) -> String {
        format!("Baixe \"{id}\", versão: {versions}")
    }
    fn replace(&self, name: &str, versions: &str, placement: Placement) -> String {
        match placement {
            Placement::TooOld => format!("Atualize {name} para: {versions}"),
            _ => format!(
                "Procure uma versão mais nova dos mods acima, ou troque {name} por: {versions}"
            ),
        }
    }
    fn none_fits(&self, name: &str) -> String {
        format!(
            "Nenhuma versão de {name} serve para todos eles. Atualize os mods acima ou remova um dos que discordam"
        )
    }
    fn match_minecraft(&self, version: &str) -> String {
        format!("Baixe a versão desses mods para Minecraft {version}, ou remova-os")
    }
    fn match_loader(&self, loader: &str) -> String {
        format!("Instale uma versão do {loader} que atenda aos mods acima")
    }
    fn match_foreign(&self, loader: &str) -> String {
        format!("Baixe a versão dele para {loader}, ou remova o arquivo")
    }
    fn keep_one(&self) -> &'static str {
        "Remova um dos dois"
    }
    fn download_again(&self) -> &'static str {
        "Apague o arquivo e baixe de novo"
    }

    fn incomplete_game(&self, count: usize) -> String {
        if count == 1 {
            "Falta 1 arquivo do próprio jogo. Nenhum mod tem culpa".into()
        } else {
            format!("Faltam {count} arquivos do próprio jogo. Nenhum mod tem culpa")
        }
    }
    fn download_game(&self) -> &'static str {
        "Baixe os arquivos pelo launcher, conectado à internet. No modo offline, ou com uma conta offline, ele pode não baixar nada ao abrir o jogo"
    }
    fn crash_heading(&self) -> &'static str {
        "O jogo fechou por causa de um erro:"
    }
    fn unknown_crash(&self) -> &'static str {
        "O jogo fechou por causa de um erro, mas não deu para saber qual mod causou"
    }
    fn missing_unknown(&self, package: &str) -> String {
        format!("Falta uma biblioteca que não reconheço ({package})")
    }
    fn for_your_game(&self) -> &'static str {
        "a que serve para o seu Minecraft e loader"
    }
    fn see_mod_page(&self) -> &'static str {
        "Veja na página dos mods acima quais outros mods eles pedem"
    }
    fn made_for_other(&self, count: usize, name: &str) -> String {
        if count == 1 {
            format!("1 mod foi feito para outra versão de {name}")
        } else {
            format!("{count} mods foram feitos para outra versão de {name}")
        }
    }
    fn update_these(&self, name: &str) -> String {
        format!("Procure uma versão desses mods feita para o seu {name}, ou remova-os")
    }
    fn client_only(&self, count: usize) -> String {
        if count == 1 {
            "1 mod usa partes do jogo que um servidor não tem".into()
        } else {
            format!("{count} mods usam partes do jogo que um servidor não tem")
        }
    }
    fn take_off_server(&self) -> &'static str {
        "Procure uma versão desses mods feita para servidores, ou tire-os do servidor"
    }
    fn update_both(&self, name: &str) -> String {
        format!("Atualize todos eles, inclusive {name}")
    }
    fn failed_to_load(&self, name: &str) -> String {
        format!("{name} não conseguiu carregar")
    }
    fn failed_mixin(&self, name: &str) -> String {
        format!(
            "{name} não conseguiu modificar o jogo. Ele pode ser de outra versão ou conflitar com outro mod"
        )
    }
    fn suspect(&self, name: &str) -> String {
        format!("Principal suspeito: {name}")
    }
    fn surfaced_in(&self, library: &str, main: &str) -> String {
        format!("O erro apareceu em {library}, mas foi {main} que o chamou")
    }
    fn try_again(&self) -> &'static str {
        "Se foi a primeira vez, tente abrir de novo: pode ter sido passageiro"
    }
    fn update_or_remove(&self, name: &str) -> String {
        format!("Se continuar, atualize {name} ou remova-o para confirmar")
    }
    fn changed_game_code(&self) -> &'static str {
        "O erro foi no código do Minecraft, em uma parte que estes mods modificam"
    }
    fn remove_one_by_one(&self) -> &'static str {
        "Atualize esses mods. Se continuar, remova um de cada vez para achar o culpado"
    }
    fn broken_thing(&self, thing: &str, name: &str) -> String {
        format!("\"{thing}\", do mod {name}, quebrou o jogo")
    }
    fn update_or_report(&self, name: &str) -> String {
        format!(
            "Atualize {name}. Se o mundo não abrir mais, restaure um backup antes de remover o mod"
        )
    }
    fn out_of_memory(&self, limit: Option<&str>) -> String {
        match limit {
            Some(limit) => format!("Faltou memória: o jogo só podia usar {limit}"),
            None => "Faltou memória para o jogo".into(),
        }
    }
    fn give_more_memory(&self) -> &'static str {
        "Aumente a memória máxima do jogo nas configurações do launcher"
    }
    fn old_java(&self, needed: u32) -> String {
        format!("O jogo ou um mod precisa do Java {needed}, e o que está em uso é mais antigo")
    }
    fn pick_java(&self, needed: u32) -> String {
        format!("Escolha o Java {needed} ou mais novo nas configurações do launcher")
    }
    fn graphics_crash(&self) -> &'static str {
        "O driver da placa de vídeo quebrou"
    }
    fn update_graphics(&self) -> &'static str {
        "Atualize o driver de vídeo. Se continuar, remova shaders e mods de gráficos"
    }
    fn native_crash(&self, library: &str) -> String {
        format!("O jogo quebrou fora do Java, em {library}")
    }
    fn no_system_memory(&self) -> &'static str {
        "O computador ficou sem memória para o jogo"
    }
    fn killed(&self) -> &'static str {
        "O jogo foi encerrado à força. Se não foi você, o computador pode ter ficado sem memória"
    }
    fn close_programs(&self) -> &'static str {
        "Feche outros programas, ou diminua a memória máxima do jogo se ela for quase toda a do computador"
    }
    fn ask_for_help(&self) -> &'static str {
        "Peça ajuda mostrando este texto e o arquivo do crash"
    }

    fn duplicate(&self, name: &str, used: &str, ignored: &str) -> String {
        format!("{name} está repetido. Será usado {used}; pode apagar: {ignored}")
    }
    fn discouraged(&self, by: &str, with: &str) -> String {
        format!("O autor de {by} não recomenda usar junto com {with}")
    }
    fn not_a_mod(&self, file: &str) -> String {
        format!("{file} não é um mod e será ignorado")
    }

    fn not_loaded(&self) -> &'static str {
        "O jogo não foi aberto: não deu para preparar os mods"
    }
    fn why_not_opened(&self) -> &'static str {
        "Sem eles, o jogo apagaria dos seus mundos tudo o que é dos mods."
    }
    fn check_connection(&self) -> &'static str {
        "Confira sua conexão com a internet e tente de novo"
    }

    fn any_version(&self) -> &'static str {
        "qualquer versão"
    }
    fn or_newer(&self, version: &str) -> String {
        format!("{version} ou mais nova")
    }
    fn newer_than(&self, version: &str) -> String {
        format!("mais nova que {version}")
    }
    fn up_to(&self, version: &str) -> String {
        format!("até {version}")
    }
    fn older_than(&self, version: &str) -> String {
        format!("anterior a {version}")
    }
    fn both(&self, min: &str, max: &str) -> String {
        format!("{min}, mas {max}")
    }
    fn or(&self) -> &'static str {
        "; ou "
    }
}
