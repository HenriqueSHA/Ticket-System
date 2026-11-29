//! Extrator de autenticação: lê o token do cabeçalho `Authorization`.

use aplicacao::Sessao;
use axum::extract::FromRequestParts;
use axum::http::header::AUTHORIZATION;
use axum::http::request::Parts;
use contrato::PREFIXO_TOKEN;
use dominio::Erro;

use crate::{EstadoApi, FalhaApi};

/// Sessão do usuário que fez a requisição (com o token usado).
pub struct Autenticado {
    pub sessao: Sessao,
    pub token: String,
}

impl FromRequestParts<EstadoApi> for Autenticado {
    type Rejection = FalhaApi;

    // não faz nada assíncrono: devolve um futuro já pronto
    fn from_request_parts(
        parts: &mut Parts,
        estado: &EstadoApi,
    ) -> impl Future<Output = Result<Self, Self::Rejection>> + Send {
        std::future::ready(autenticar(parts, estado))
    }
}

fn autenticar(parts: &Parts, estado: &EstadoApi) -> Result<Autenticado, FalhaApi> {
    let token = parts
        .headers
        .get(AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix(PREFIXO_TOKEN))
        .ok_or_else(|| Erro::acesso_negado("faça login para continuar"))?;
    let sessao =
        estado.sessao_do_token(token).ok_or_else(|| Erro::acesso_negado("sessão expirada. Entre novamente"))?;
    Ok(Autenticado { sessao, token: token.to_string() })
}
