use serde::{Deserialize, Serialize};

#[derive(Serialize,Deserialize)]
pub struct CreateWebsiteInput{
    url: String
}