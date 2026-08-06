const PERSONAL_ACCESS_TOKEN_PREFIX: &str = "at-";

pub(super) enum JarvisAccessToken<'a> {
    PersonalAccessToken(&'a str),
    AgentIdentityJwt(&'a str),
}

pub(super) fn classify_jarvis_access_token(access_token: &str) -> JarvisAccessToken<'_> {
    if access_token.starts_with(PERSONAL_ACCESS_TOKEN_PREFIX) {
        JarvisAccessToken::PersonalAccessToken(access_token)
    } else {
        JarvisAccessToken::AgentIdentityJwt(access_token)
    }
}

#[cfg(test)]
#[path = "access_token_tests.rs"]
mod tests;
