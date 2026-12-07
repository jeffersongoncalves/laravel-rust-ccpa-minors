use laravel::config::Env;
use laravel::testing::prelude::*;
use laravel_rust_ccpa_minors::{
    AssuranceMethod, CcpaMinorsServiceProvider, age, allows_sale_or_sharing, assure, guardians,
    has_opted_in, is_under_opt_in_age, is_verified_adult, link, needs_parent, opt_in,
    revoke_opt_in, without_opt_in,
};
use laravel_rust_privacy::Subject;

fn app(treat_unknown: &'static str) -> Application {
    Application::configure()
        .replace_env(Env::from_iter([
            ("APP_ENV", "testing"),
            (
                "APP_KEY",
                "base64:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=",
            ),
            ("DB_CONNECTION", "primary"),
            ("DATABASE_URL", "sqlite::memory:"),
            ("CCPA_MINORS_TREAT_UNKNOWN_AS_MINOR", treat_unknown),
        ]))
        .with_providers(|providers| {
            providers.add(CcpaMinorsServiceProvider);
        })
        .refresh_database()
        .create()
}

#[tokio::test]
async fn opt_in_by_age_and_parent() {
    app("false")
        .scope(async || {
            let ana = Subject::new("User", 1);
            let dad = Subject::new("User", 2);
            let teen = Subject::new("User", 3);
            let bob = Subject::new("User", 4);

            assert_eq!(age(Some(&ana)).await?, None);
            assert!(!needs_parent(Some(&ana)).await?, "actual knowledge only");
            assert!(allows_sale_or_sharing(Some(&ana)).await?);
            assert!(allows_sale_or_sharing(None).await?);
            assert!(
                assure(&ana, 131, AssuranceMethod::Document, None)
                    .await
                    .is_err()
            );

            assure(&ana, 30, AssuranceMethod::SelfDeclaration, None).await?;
            assure(&ana, 12, AssuranceMethod::Document, Some("idnow")).await?;
            assert_eq!(age(Some(&ana)).await?, Some(12), "reliable result wins");
            assert!(needs_parent(Some(&ana)).await?);
            assert!(!allows_sale_or_sharing(Some(&ana)).await?);
            assert!(opt_in(&ana, None).await.is_err(), "under 13 needs a parent");

            let pending = link(&ana, &dad, Some("father"), false).await?;
            assert!(
                opt_in(&ana, Some(&pending)).await.is_err(),
                "unverified link"
            );
            let other = link(&teen, &dad, None, true).await?;
            assert!(
                opt_in(&ana, Some(&other)).await.is_err(),
                "another minor's link"
            );
            let mut verified = pending;
            verified.verify().await?;
            assert_eq!(guardians(&ana).await?, std::slice::from_ref(&dad));
            opt_in(&ana, Some(&verified)).await?;
            assert!(allows_sale_or_sharing(Some(&ana)).await?);

            assure(&teen, 14, AssuranceMethod::OsSignal, None).await?;
            assert!(is_under_opt_in_age(Some(&teen)).await?);
            assert!(!needs_parent(Some(&teen)).await?);
            assert_eq!(without_opt_in().await?, std::slice::from_ref(&teen));
            opt_in(&teen, None).await?;
            assert!(has_opted_in(&teen).await?);
            assert!(without_opt_in().await?.is_empty());
            revoke_opt_in(&teen).await?;
            assert!(!allows_sale_or_sharing(Some(&teen)).await?);

            assure(&teen, 12, AssuranceMethod::Document, None).await?;
            opt_in(&teen, Some(&other)).await?;
            revoke_opt_in(&teen).await?;
            assure(&bob, 12, AssuranceMethod::SelfDeclaration, None).await?;
            assert!(needs_parent(Some(&bob)).await?);

            assure(&bob, 40, AssuranceMethod::VerifiableCredential, None).await?;
            assert!(is_verified_adult(Some(&bob)).await?);
            assert!(allows_sale_or_sharing(Some(&bob)).await?);
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn unknown_age_counts_as_under_13_when_configured() {
    app("true")
        .scope(async || {
            let ana = Subject::new("User", 1);
            assert!(needs_parent(Some(&ana)).await?);
            assert!(!allows_sale_or_sharing(Some(&ana)).await?);
            assert!(!allows_sale_or_sharing(None).await?);
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn own_opt_in_stops_counting_under_13() {
    app("false")
        .scope(async || {
            let teen = Subject::new("User", 1);
            assure(&teen, 14, AssuranceMethod::SelfDeclaration, None).await?;
            opt_in(&teen, None).await?;
            assert!(has_opted_in(&teen).await?);
            assure(&teen, 12, AssuranceMethod::Document, None).await?;
            assert!(!has_opted_in(&teen).await?, "now known to be under 13");
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}
