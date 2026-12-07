use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("ccpa_age_assurances", |table| {
            table.id();
            table.string("subject_type");
            table.string("subject_id");
            // The age at assured_at: never the document, selfie or birth date.
            table.integer("age");
            table.string("method").length(30);
            table.string("provider").nullable();
            table.timestamp("assured_at");
            table.timestamp("expires_at").nullable();
            table.timestamp("created_at");
            table.timestamp("updated_at");
            table.index(["subject_type", "subject_id"]);
        })
        .await?;
    tx.schema()
        .create("ccpa_guardian_links", |table| {
            table.id();
            table.string("minor_type");
            table.string("minor_id");
            table.string("guardian_type");
            table.string("guardian_id");
            table.string("relationship").nullable();
            table.timestamp("verified_at").nullable();
            table.timestamp("revoked_at").nullable();
            table.timestamp("created_at");
            table.timestamp("updated_at");
            table.index(["minor_type", "minor_id"]);
            table.index(["guardian_type", "guardian_id"]);
        })
        .await?;
    tx.schema()
        .create("ccpa_minor_opt_ins", |table| {
            table.id();
            table.string("subject_type");
            table.string("subject_id");
            // Null when the consumer (13 to 15) opted in; the guardian link when a parent did.
            table.big_integer("guardian_link_id").nullable();
            table.timestamp("opted_in_at");
            table.timestamp("revoked_at").nullable();
            table.timestamp("created_at");
            table.timestamp("updated_at");
            table.index(["subject_type", "subject_id"]);
        })
        .await
}
