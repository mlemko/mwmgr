use reqwest;
use tokio;
use serde_json;
use serde::Deserialize;


// Library containing all the functions related to dealing with the Steamworks Web API.
// (This is where all the POST request stuff lives)
struct WorkshopID {
    fileid: u64,
}

impl From<u64> for WorkshopID {
    fn from(value: u64) -> Self {
        WorkshopID { fileid: value }
    }
}

struct SteamWebInstance {
    client: reqwest::Client,
}

#[derive(Deserialize, Debug)]
struct Tag {
    tag: String
}

#[derive(Deserialize, Debug)]
struct PublishedFileDetails {
    ban_reason: String,
    banned: u64,
    consumer_app_id: u64,
    creator: String,
    creator_app_id: u64,
    description: String,
    favorited: u64,
    file_size: String,
    file_url: String,
    filename: String,
    hcontent_file: String,
    hcontent_preview: String,
    lifetime_favorited: u64,
    lifetime_subscriptions: u64,
    preview_url: String,
    publishedfileid: String,
    result: u16,
    subscriptions: u64,
    tags: Vec<Tag>,
    time_created: i64,
    time_updated: i64,
    title: String,
    views: u64,
    visibility: u16,
}

impl PublishedFileDetails {
    fn from_value(v: serde_json::Value) -> Option<Vec<PublishedFileDetails>> {
        match v.get("response") {
            Some(res) => {
                match res.get("publishedfiledetails") {
                    Some(details) => serde_json::from_value(details.clone()).unwrap_or(None),
                    None => None,
                }
            },
            None => None,
        }
    }
}

impl SteamWebInstance {
    fn new() -> SteamWebInstance {
        // default for now.
        SteamWebInstance {
            client: reqwest::Client::new(),
        }
    }

    async fn get_workshop_item(&self, id: WorkshopID) -> Result<reqwest::Response, reqwest::Error> {

        let res = self
            .client
            .post("https://api.steampowered.com/ISteamRemoteStorage/GetPublishedFileDetails/v1/")
            .header("Content-Type", "application/x-www-form-urlencoded")
            .body(format!("itemcount=1&publishedfileids%5B0%5D={}", id.fileid)) // i don't know why i can't just use form() but it returns a 400
            .send()
            .await;

        res
    }
}

#[tokio::test]
async fn workshop_item_network_grab() {
    let steam_web_handler = SteamWebInstance::new();

    // this is an item for CS2
    // TODO: see if this is okay? find a good replacement for testing webapi
    let workshop_item = WorkshopID { fileid: 3844430277 };
    let res = steam_web_handler.get_workshop_item(workshop_item).await;

    assert!(res.is_ok());
    let reswrap = res.unwrap();
    
    println!("{:#?}",reswrap);

    let body: serde_json::Value = serde_json::from_str(&reswrap.text().await.unwrap()).unwrap();
    println!("{:#?}", body);

    let file_details = PublishedFileDetails::from_value(body);
    
    assert!(file_details.is_some());

    println!("{:#?}", file_details);

}
