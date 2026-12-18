//! Static regression guard for the organization-login SQL scope (API_SPEC
//! §10.4.2).
//!
//! The course module's tables are organization-owned business records
//! (categories, instructors, catalog, offerings, sections, lessons,
//! enrollments, progress and the question bank). They are not read-only base
//! reference data, so an ORGANIZATION login binds its resolved organization
//! exactly. `organization_id = '0'` or an `IN (..., 0)` list would silently
//! widen the login to the tenant-global bucket. A `$n = '0'` parameter branch
//! would let a TENANT login (scope `0`) read every organization, which
//! API_SPEC §10.4 forbids as well.
//!
//! `check-tenant-isolation-sql.mjs` enforces this statically over the whole
//! repository. This test keeps the same invariant visible to `cargo test`
//! without requiring a PostgreSQL profile.

const ORGANIZATION_SCOPED_SOURCES: &[(&str, &str)] = &[
    (
        "postgres_adapters.rs",
        include_str!("../src/repository/postgres_adapters.rs"),
    ),
    (
        "postgres_course_repository_port.rs",
        include_str!("../src/repository/postgres_course_repository_port.rs"),
    ),
    (
        "postgres_question_bank.rs",
        include_str!("../src/repository/postgres_question_bank.rs"),
    ),
    (
        "studio_repository.rs",
        include_str!("../src/repository/studio_repository.rs"),
    ),
];

/// Detects `organization_id = $n OR $n = '0'`, where a TENANT login's zero
/// scope would drop the organization predicate entirely.
fn has_tenant_scope_parameter_branch(source: &str) -> bool {
    let normalized = source.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut offset = 0;
    while let Some(position) = normalized[offset..].find("organization_id = $") {
        let start = offset + position;
        let tail = &normalized[start..];
        let end = tail.find(')').unwrap_or(tail.len());
        let predicate = &tail[..end];
        if predicate.contains(" OR $") && predicate.contains("= '0'") {
            return true;
        }
        offset = start + 1;
    }
    false
}

#[test]
fn organization_login_predicates_bind_the_resolved_organization_exactly() {
    for (name, source) in ORGANIZATION_SCOPED_SOURCES {
        assert!(
            !source.contains("organization_id = '0'"),
            "{name} widens an organization predicate to the tenant-global sentinel 0"
        );
        assert!(
            !source.contains("organization_id = 0"),
            "{name} widens an organization predicate to the tenant-global sentinel 0"
        );
        assert!(
            !source.contains("organization_id IN ("),
            "{name} lists organizations instead of binding the resolved organization"
        );
        assert!(
            !has_tenant_scope_parameter_branch(source),
            "{name} keeps a `$n = '0'` branch that lets a TENANT login read every organization"
        );
    }
}
