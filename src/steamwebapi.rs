use reqwest;
use serde::Deserialize;
use serde_json::{self, json};
use tokio;

// Library containing all the functions related to dealing with the Steamworks Web API.
// (This is where all the POST request stuff lives)
struct WorkshopID {
    file_id: u64,
}

impl From<u64> for WorkshopID {
    fn from(value: u64) -> Self {
        WorkshopID { file_id: value }
    }
}

impl From<WorkshopID> for u64 {
    fn from(value: WorkshopID) -> Self {
        value.file_id
    }
}

struct SteamWebInstance {
    client: reqwest::Client,
}

#[derive(Deserialize, Debug, PartialEq)]
struct Tag {
    tag: String,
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
    fn from_value(v: &serde_json::Value) -> Option<Vec<PublishedFileDetails>> {
        match v.get("response") {
            Some(res) => match res.get("publishedfiledetails") {
                Some(details) => serde_json::from_value(details.clone()).unwrap_or(None),
                None => None,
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

    async fn get_workshop_item(&self, id: &WorkshopID) -> Result<reqwest::Response, reqwest::Error> {

        let res = self
            .client
            .post("https://api.steampowered.com/ISteamRemoteStorage/GetPublishedFileDetails/v1/")
            .header("Content-Type", "application/x-www-form-urlencoded")
            .body(format!(
                "itemcount=1&publishedfileids%5B0%5D={}",
                id.file_id
            )) // i don't know why i can't just use form() but it returns a 400
            .send()
            .await;

        res
    }

    async fn get_workshop_items(&self, ids: &[WorkshopID]) -> Result<reqwest::Response, reqwest::Error> {

        let mut body = format!("itemcount={}", ids.len());
        for (i, id) in ids.iter().enumerate() {
            body += &format!("&publishedfileids%5B{}%5D={}", i, id.file_id);
        }

        let res = self
            .client
            .post("https://api.steampowered.com/ISteamRemoteStorage/GetPublishedFileDetails/v1/")
            .header("Content-Type", "application/x-www-form-urlencoded")
            .body(body) // i don't know why i can't just use form() but it returns a 400
            .send()
            .await;

        res
    }
}

/// Test a live API call for a single file detail, and check that the response fits our structs.
#[tokio::test]
async fn test_workshop_item_network_grab() {
    let steam_web_handler = SteamWebInstance::new();

    // this is an item for CS2
    // TODO: see if this is okay? find a good replacement for testing webapi
    let workshop_item = 3844430277.into();
    let res = steam_web_handler.get_workshop_item(&workshop_item).await;

    assert!(res.is_ok());
    let reswrap = res.unwrap();

    println!("{:#?}", reswrap);

    let body: serde_json::Value = serde_json::from_str(&reswrap.text().await.unwrap()).unwrap();
    println!("{:#?}", body);

    let file_details = PublishedFileDetails::from_value(&body).unwrap();

    // TODO: test to make sure its getting the expected data, idk how tho.
    println!("{:#?}", file_details);
}

/// Test a live API call for multiple file details, and check that the response fits our structs.
#[tokio::test]
async fn test_workshop_items_network_grab() {
    let steam_web_handler = SteamWebInstance::new();

    // also CS2 items
    // TODO: see if this is okay? find a good replacement for testing webapi
    let workshop_items = [3844430277.into(), 3822716730.into(), 3070284069.into()];
    let res = steam_web_handler.get_workshop_items(&workshop_items).await;

    assert!(res.is_ok());
    let reswrap = res.unwrap();

    println!("{:#?}", reswrap);

    let body: serde_json::Value = serde_json::from_str(&reswrap.text().await.unwrap()).unwrap();
    println!("{:#?}", body);

    let file_details = PublishedFileDetails::from_value(&body).unwrap();

    // TODO: test to make sure its getting the expected data, idk how tho.
    println!("{:#?}", file_details);
}

/// Check if the Value -> PublishedFileDetail conversion fails as expected
#[test]
fn test_value_conversion_fail() {
    let missing_details = json!({"response": { "publicfiledetails": [] }});
    let broken_response = json!({"resp": {}});

    assert!(
        PublishedFileDetails::from_value(&missing_details).is_none(),
        "from_value() failed for missing_details"
    );
    assert!(
        PublishedFileDetails::from_value(&broken_response).is_none(),
        "from_value() failed for broken_response"
    );
}

// Check if Value -> PublishedFileDetail assigns the correct values n stuff
#[test]
fn test_value_conversion_success() {
    let proper_response = json!({
            "response": {
                "publishedfiledetails": [
                {
                    "ban_reason": "200",
                    "banned": 300,
                    "consumer_app_id": 400,
                    "creator": "500",
                    "creator_app_id": 600,
                    "description": "Bacon ipsum dolor amet porchetta flank pork, proident cupim est ball tip qui exercitation. Tenderloin deserunt eu ham hock quis strip steak porchetta fatback dolore in ex occaecat short ribs fugiat velit. Incididunt tempor commodo, ham hock pork chop turducken chislic shankle adipisicing dolore. Short loin labore tenderloin pork chop corned beef tongue beef.",
                    "favorited": 700,
                    "file_size": "800",
                    "file_url": "900",
                    "filename": "1000",
                    "hcontent_file": "1100",
                    "hcontent_preview": "1200",
                    "lifetime_favorited": 1300,
                    "lifetime_subscriptions": 1400,
                    "preview_url": "1500",
                    "publishedfileid": "1600",
                    "result": 1700,
                    "subscriptions": 1800,
                    "tags": [
                        {
                            "tag": "1900",
                        },
                        {
                            "tag": "2000",
                        },
                        {
                            "tag": "2100",
                        },
                    ],
                    "time_created": 2200,
                    "time_updated": 2300,
                    "title": "2400",
                    "views": 2500,
                    "visibility": 2600,
                },
                ],
            "result": 1,
            "resultcount": 1,
        },
    });

    println!("{:#?}", proper_response);

    let conversion = PublishedFileDetails::from_value(&proper_response);

    assert!(conversion.is_some());

    let conversion_uw = conversion.unwrap();

    println!("{:#?}", conversion_uw);

    // check that the values are assigned correctly.
    assert_eq!(conversion_uw.len(), 1);
    assert_eq!(conversion_uw[0].ban_reason, "200");
    assert_eq!(conversion_uw[0].banned, 300);
    assert_eq!(conversion_uw[0].consumer_app_id, 400);
    assert_eq!(conversion_uw[0].creator, "500");
    assert_eq!(conversion_uw[0].creator_app_id, 600);
    assert_eq!(
        conversion_uw[0].description,
        "Bacon ipsum dolor amet porchetta flank pork, proident cupim est ball tip qui exercitation. Tenderloin deserunt eu ham hock quis strip steak porchetta fatback dolore in ex occaecat short ribs fugiat velit. Incididunt tempor commodo, ham hock pork chop turducken chislic shankle adipisicing dolore. Short loin labore tenderloin pork chop corned beef tongue beef."
    );
    assert_eq!(conversion_uw[0].favorited, 700);
    assert_eq!(conversion_uw[0].file_size, "800");
    assert_eq!(conversion_uw[0].file_url, "900");
    assert_eq!(conversion_uw[0].filename, "1000");
    assert_eq!(conversion_uw[0].hcontent_file, "1100");
    assert_eq!(conversion_uw[0].hcontent_preview, "1200");
    assert_eq!(conversion_uw[0].lifetime_favorited, 1300);
    assert_eq!(conversion_uw[0].lifetime_subscriptions, 1400);
    assert_eq!(conversion_uw[0].preview_url, "1500");
    assert_eq!(conversion_uw[0].publishedfileid, "1600");
    assert_eq!(conversion_uw[0].result, 1700);
    assert_eq!(conversion_uw[0].subscriptions, 1800);
    assert_eq!(conversion_uw[0].tags.len(), 3);

    assert!(conversion_uw[0].tags.contains(&Tag {
        tag: "1900".to_string()
    }));
    assert!(conversion_uw[0].tags.contains(&Tag {
        tag: "2000".to_string()
    }));
    assert!(conversion_uw[0].tags.contains(&Tag {
        tag: "2100".to_string()
    }));

    assert_eq!(conversion_uw[0].time_created, 2200);
    assert_eq!(conversion_uw[0].time_updated, 2300);
    assert_eq!(conversion_uw[0].title, "2400");
    assert_eq!(conversion_uw[0].views, 2500);
    assert_eq!(conversion_uw[0].visibility, 2600);
}
