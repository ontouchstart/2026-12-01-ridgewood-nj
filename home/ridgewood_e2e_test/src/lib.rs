use ridgewood_marketing_api::Municipality;

#[tokio::test]
async fn test_get_ridgewood_endpoint() {
    let url = std::env::var("WEB_API_URL").expect("WEB_API_URL must be set");
    
    // Fetch the data
    let response = reqwest::get(format!("{}/towns/ridgewood", url))
        .await
        .expect("Failed to send request");

    assert_eq!(response.status(), 200);

    // Parse the JSON
    let data: Municipality = response
        .json()
        .await
        .expect("Failed to parse JSON into Municipality struct");

    // Print the result to the console so we can see it working!
    println!("E2E Test Success! Data received: {}", data.name);

    // Final assertions
    assert_eq!(data.name, "Ridgewood");
    assert_eq!(data.id, 101);
    assert_eq!(data.state_code, "NJ");
}
