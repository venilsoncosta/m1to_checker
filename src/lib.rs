pub fn verificar_goleiro(nome: &str) -> Result<&str, String> {
    let m1to = "rogério ceni";

    if nome.to_lowercase() == m1to {
        Ok("Obrigado, Rogério Ceni")
    } else {
        Err(format!("Erro: '{}' não é o M1to. O programa só aceita o maior de todos. ", nome))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valida_m1to() {
        assert!(verificar_goleiro("Rogério Ceni").is_ok());
    }

    #[test]
    fn test_recusa_outros() {
        assert!(verificar_goleiro("Dida").is_err());
    }
}
