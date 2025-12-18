use std::io::Write;
use rand::Rng;

const IMAGE_PATH: &str = "tmp.png";

/// Change the number of Pokémon that can appear, by default it's the og 151
const GENERATION_LIMIT: i32 = 151;

/// Similar style to #[rascii_art::charsets::BLOCK] but with less variance, used to block out the silhouette
pub const BLACK_OUT: &[&str] = &[" ", "▒", "█", "█", "█", "█", "█", "█", "█", "█", "█"];

#[derive(serde::Deserialize, Debug)]
struct PokeImplSprites {
  front_default: String,
}

#[derive(serde::Deserialize, Debug)]
struct PokeImplResponse {
  name: String,
  sprites: PokeImplSprites,
}

struct PokeImpl {
  endpoint: &'static str,
  client: reqwest::Client,
}

impl PokeImpl {
  pub fn new() -> PokeImpl {
    PokeImpl {
      endpoint: "https://pokeapi.co/api/v2/pokemon/",
      client: reqwest::Client::new(),
    }
  }

  /// Fetch and return a random Pokemon from the Poke api
  pub async fn fetch(self) -> anyhow::Result<PokeImplResponse> {
    let mut rng = rand::rng();
    let number = rng.random_range(1..=GENERATION_LIMIT);

    let url = format!("{}{}", self.endpoint, number);

    let response = self.client.get(&url).send().await?;
    let pokemon: PokeImplResponse = response.json::<PokeImplResponse>().await?;

    Ok(pokemon)
  }
}

/// Render and print a the given Pokemon's sprite
async fn render(pokemon: &PokeImplResponse, black_out: bool) -> anyhow::Result<()> {
  let image = reqwest::get(&pokemon.sprites.front_default).await?.bytes().await?;
  std::fs::write(IMAGE_PATH, &image)?;

  let mut buffer = String::new();

  let (charset, colourful) = if black_out {
    (BLACK_OUT, false)
  } else {
    (rascii_art::charsets::BLOCK, true)
  };

  let opts = rascii_art::RenderOptions::new()
    .width(100)
    .colored(colourful)
    .charset(charset);

  rascii_art::render_to(IMAGE_PATH, &mut buffer, &opts)?;
  std::fs::remove_file(IMAGE_PATH)?;

  println!("{buffer}");
  std::io::stdout().flush()?;

  Ok(())
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
  loop {
    let poke = PokeImpl::new();
    let pokemon = poke.fetch().await?;

    render(&pokemon, true).await?;
    print!("Who's that Pokémon? ");
    std::io::stdout().flush()?;

    let mut input = String::new();
    std::io::stdin().read_line(&mut input)?;

    match input.trim() {
      "quit" => break,
      guess if guess.eq_ignore_ascii_case(&pokemon.name) => {
        println!("You're Correct! It was {}", pokemon.name);
      }
      _ => {
        println!("Unlucky! It was {}", pokemon.name);
      }
    }

    render(&pokemon, false).await?;
    tokio::time::sleep(std::time::Duration::from_secs(2)).await;
  };

  Ok(())
}
