use analyzer::{lexer::Token, token_iterator::TokenIterator};
use reqwest::Client;

pub async fn run() -> Result<(), Box<dyn std::error::Error>> {
    println!("");
    let client = Client::builder().build()?;
    let resp = client
        .get("https://people.irisa.fr/Martin.Quinson/")
        .send()
        .await?;

    println!("{resp:#?}");
    let text = resp.text().await?;
    println!("{}", &text[0..100]);

    let b = TokenIterator::new(&text);
    let mut depth: u16 = 0;
    for token in b {
        if token == Token::LAngleBracket {
            depth += 1;
        }
        if token == Token::RAngleBracket {
            depth -= 1;
            print!("{token}");
            println!("");
            for _ in 0..depth {
                print!("  ");
            }
            continue;
        }
        print!("{token} ");
    }

    Ok(())
}
