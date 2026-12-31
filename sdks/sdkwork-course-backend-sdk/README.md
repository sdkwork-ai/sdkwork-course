# SDKWork Course Backend SDK

This SDK family is generated from the `sdkwork-course-backend-api` authority
contract for `/backend/v3/api`.

## Contract

- SDK family: `sdkwork-course-backend-sdk`
- API authority: `sdkwork-course-backend-api`
- API prefix: `/backend/v3/api`
- Audience: backend consoles, operators, control-plane integrations, and admin automation
- Package: `@sdkwork/course-backend-sdk`
- Generated language: TypeScript
- OpenAPI authority: `openapi/sdkwork-course-backend-api.openapi.yaml`
- Generator input: `openapi/sdkwork-course-backend-api.sdkgen.yaml`
- Owner-only operations: `72`
- Generated resource classes: `17`
- SDK dependencies: `[]`

Clients call generated resource methods for course management, instructors,
offerings, sections, lessons, resource references, live sessions, enrollments,
progress, comment moderation, application review, reports, and audit queries.
Auth tokens are supplied through generated SDK auth/bootstrap APIs; clients
must not send `X-Request-Id`.

## Generation

Run from the `sdkwork-course` repository root:

```powershell
powershell -ExecutionPolicy Bypass -File .\sdks\sdkwork-course-backend-sdk\bin\generate-sdk.ps1 -Languages typescript
```

The wrapper calls `../sdkwork-sdk-generator/bin/sdkgen.js`
from `@sdkwork/sdk-generator` version `1.0.0` with `--standard-profile sdkwork-v3`.

Generated output:

- TypeScript workspace: `sdkwork-course-backend-sdk-typescript`
- Transport root: `sdkwork-course-backend-sdk-typescript/generated/server-openapi`

Do not hand-edit files under `generated/server-openapi`. Fix the OpenAPI
authority or generator input, then regenerate.

## Verification

```powershell
node --test scripts/course-workspace-boundary.test.mjs
powershell -ExecutionPolicy Bypass -File .\sdks\sdkwork-course-backend-sdk\bin\generate-sdk.ps1 -Languages typescript
node .\sdks\sdkwork-course-backend-sdk\sdkwork-course-backend-sdk-typescript\generated\server-openapi\bin\publish-core.mjs --language typescript --project-dir .\sdks\sdkwork-course-backend-sdk\sdkwork-course-backend-sdk-typescript\generated\server-openapi --action check
node .\sdks\sdkwork-course-backend-sdk\sdkwork-course-backend-sdk-typescript\generated\server-openapi\bin\publish-core.mjs --language typescript --project-dir .\sdks\sdkwork-course-backend-sdk\sdkwork-course-backend-sdk-typescript\generated\server-openapi --action build
```

## SDKWork Documentation Contract

Domain: content
Capability: course
Package type: sdk-family
Status: standard

### Public API

Public exports are declared in `specs/component.spec.json` under `contracts.publicExports`.

### Required SDK Surface

- `SdkworkBackendClient`
- `createClient`

### Configuration

Configuration keys and runtime entrypoints are declared in `specs/component.spec.json`.

### SaaS/Private/Local Behavior

This module follows the canonical standards linked from `specs/component.spec.json`, including deployment and runtime configuration rules where applicable.

### Security

Do not add secrets, live tokens, manual auth headers, or app-local credential handling to this module.

### Extension Points

Extension points are limited to declared public exports, runtime entrypoints, SDK clients, events, and config keys.

### Verification

- `node --test scripts/course-workspace-boundary.test.mjs`
- `powershell -ExecutionPolicy Bypass -File sdks/sdkwork-course-backend-sdk/bin/generate-sdk.ps1 -Languages typescript`
- `node sdks/sdkwork-course-backend-sdk/sdkwork-course-backend-sdk-typescript/generated/server-openapi/bin/publish-core.mjs --language typescript --project-dir sdks/sdkwork-course-backend-sdk/sdkwork-course-backend-sdk-typescript/generated/server-openapi --action check`
- `node sdks/sdkwork-course-backend-sdk/sdkwork-course-backend-sdk-typescript/generated/server-openapi/bin/publish-core.mjs --language typescript --project-dir sdks/sdkwork-course-backend-sdk/sdkwork-course-backend-sdk-typescript/generated/server-openapi --action build`

### Owner And Status

Owner and lifecycle status are tracked in `specs/component.spec.json`.

<!-- sdkwork:sdk-docs:start -->
<!-- sdkwork-docs:hash=ed9b4d848d0afd04c20c0ae9fa7abf97deddd4c9357c5b5cc71c5181bdb269fc template=1 -->
## SDK Capability Reference (Generated)

> Generated from `sdk-manifest.json`, `specs/component.spec.json`, and the family OpenAPI contract by `sdkwork-specs/tools/sync-sdk-docs.mjs`. Do not edit this block by hand; run the sync command after regenerating the SDK.

### Contract

| Fact | Value |
| --- | --- |
| Title | SDKWork Course Backend API SDK |
| SDK family | `sdkwork-course-backend-sdk` |
| SDK owner | `sdkwork-course` |
| API authority | `sdkwork-course-backend-api` |
| Surface | `backend-api` |
| API prefix | `/backend/v3/api` |
| Protocol | `http-openapi` |
| Auth | dual-token |
| Primary client | `SdkworkBackendClient` |
| License | `AGPL-3.0-or-later` |

### Resource Operations

| Resource | Action | HTTP | Auth | Call path | Summary |
| --- | --- | --- | --- | --- | --- |
| `courseCategories` | `list` | `GET /backend/v3/api/course_categories` | dual-token | `courseCategories.list` | course Categories list. |
| `courseCategories` | `create` | `POST /backend/v3/api/course_categories` | dual-token | `courseCategories.create` | course Categories create. |
| `courseCategories` | `update` | `PATCH /backend/v3/api/course_categories/{categoryId}` | dual-token | `courseCategories.update` | course Categories update. |
| `courseCategories` | `delete` | `DELETE /backend/v3/api/course_categories/{categoryId}` | dual-token | `courseCategories.delete` | course Categories delete. |
| `courseCategories` | `update` | `PUT /backend/v3/api/course_categories/reorder` | dual-token | `courseCategories.update` | course Categories reorder. |
| `courseInstructors` | `list` | `GET /backend/v3/api/course_instructors` | dual-token | `courseInstructors.list` | course Instructors list. |
| `courseInstructors` | `create` | `POST /backend/v3/api/course_instructors` | dual-token | `courseInstructors.create` | course Instructors create. |
| `courseInstructors` | `retrieve` | `GET /backend/v3/api/course_instructors/{instructorId}` | dual-token | `courseInstructors.retrieve` | course Instructors retrieve. |
| `courseInstructors` | `update` | `PATCH /backend/v3/api/course_instructors/{instructorId}` | dual-token | `courseInstructors.update` | course Instructors update. |
| `courseInstructors.status` | `update` | `PATCH /backend/v3/api/course_instructors/{instructorId}/status` | dual-token | `courseInstructors.status.update` | course Instructors status update. |
| `courses` | `list` | `GET /backend/v3/api/courses` | dual-token | `courses.list` | courses list. |
| `courses` | `create` | `POST /backend/v3/api/courses` | dual-token | `courses.create` | courses create. |
| `courses` | `retrieve` | `GET /backend/v3/api/courses/{courseId}` | dual-token | `courses.retrieve` | courses retrieve. |
| `courses` | `update` | `PATCH /backend/v3/api/courses/{courseId}` | dual-token | `courses.update` | courses update. |
| `courses` | `delete` | `DELETE /backend/v3/api/courses/{courseId}` | dual-token | `courses.delete` | courses delete. |
| `courses` | `publish` | `POST /backend/v3/api/courses/{courseId}/publish` | dual-token | `courses.publish` | courses publish. |
| `courses` | `unpublish` | `POST /backend/v3/api/courses/{courseId}/unpublish` | dual-token | `courses.unpublish` | courses unpublish. |
| `courseOfferings` | `list` | `GET /backend/v3/api/courses/{courseId}/offerings` | dual-token | `courseOfferings.list` | course Offerings list. |
| `courseOfferings` | `create` | `POST /backend/v3/api/courses/{courseId}/offerings` | dual-token | `courseOfferings.create` | course Offerings create. |
| `courseOfferings` | `retrieve` | `GET /backend/v3/api/course_offerings/{offeringId}` | dual-token | `courseOfferings.retrieve` | course Offerings retrieve. |
| `courseOfferings` | `update` | `PATCH /backend/v3/api/course_offerings/{offeringId}` | dual-token | `courseOfferings.update` | course Offerings update. |
| `courseOfferings` | `delete` | `DELETE /backend/v3/api/course_offerings/{offeringId}` | dual-token | `courseOfferings.delete` | course Offerings delete. |
| `courseOfferings` | `publish` | `POST /backend/v3/api/course_offerings/{offeringId}/publish` | dual-token | `courseOfferings.publish` | course Offerings publish. |
| `courseOfferings` | `close` | `POST /backend/v3/api/course_offerings/{offeringId}/close` | dual-token | `courseOfferings.close` | course Offerings close. |
| `courseSections` | `list` | `GET /backend/v3/api/courses/{courseId}/sections` | dual-token | `courseSections.list` | course Sections list. |
| `courseSections` | `create` | `POST /backend/v3/api/courses/{courseId}/sections` | dual-token | `courseSections.create` | course Sections create. |
| `courseSections` | `update` | `PATCH /backend/v3/api/course_sections/{sectionId}` | dual-token | `courseSections.update` | course Sections update. |
| `courseSections` | `delete` | `DELETE /backend/v3/api/course_sections/{sectionId}` | dual-token | `courseSections.delete` | course Sections delete. |
| `courseSections` | `update` | `PUT /backend/v3/api/courses/{courseId}/sections/reorder` | dual-token | `courseSections.update` | course Sections reorder. |
| `courseLessons` | `list` | `GET /backend/v3/api/courses/{courseId}/lessons` | dual-token | `courseLessons.list` | course Lessons list. |
| `courseLessons` | `create` | `POST /backend/v3/api/courses/{courseId}/lessons` | dual-token | `courseLessons.create` | course Lessons create. |
| `courseLessons` | `retrieve` | `GET /backend/v3/api/course_lessons/{lessonId}` | dual-token | `courseLessons.retrieve` | course Lessons retrieve. |
| `courseLessons` | `update` | `PATCH /backend/v3/api/course_lessons/{lessonId}` | dual-token | `courseLessons.update` | course Lessons update. |
| `courseLessons` | `delete` | `DELETE /backend/v3/api/course_lessons/{lessonId}` | dual-token | `courseLessons.delete` | course Lessons delete. |
| `courseLessons` | `update` | `PUT /backend/v3/api/courses/{courseId}/lessons/reorder` | dual-token | `courseLessons.update` | course Lessons reorder. |
| `courseResources` | `list` | `GET /backend/v3/api/course_lessons/{lessonId}/resources` | dual-token | `courseResources.list` | course Resources list. |
| `courseResources` | `create` | `POST /backend/v3/api/course_lessons/{lessonId}/resources` | dual-token | `courseResources.create` | course Resources create. |
| `courseResources` | `update` | `PATCH /backend/v3/api/course_resources/{resourceRefId}` | dual-token | `courseResources.update` | course Resources update. |
| `courseResources` | `delete` | `DELETE /backend/v3/api/course_resources/{resourceRefId}` | dual-token | `courseResources.delete` | course Resources delete. |
| `courseLiveSessions` | `list` | `GET /backend/v3/api/course_live_sessions` | dual-token | `courseLiveSessions.list` | course Live Sessions list. |
| `courseLiveSessions` | `create` | `POST /backend/v3/api/course_live_sessions` | dual-token | `courseLiveSessions.create` | course Live Sessions create. |
| `courseLiveSessions` | `retrieve` | `GET /backend/v3/api/course_live_sessions/{liveSessionId}` | dual-token | `courseLiveSessions.retrieve` | course Live Sessions retrieve. |
| `courseLiveSessions` | `update` | `PATCH /backend/v3/api/course_live_sessions/{liveSessionId}` | dual-token | `courseLiveSessions.update` | course Live Sessions update. |
| `courseLiveSessions` | `start` | `POST /backend/v3/api/course_live_sessions/{liveSessionId}/start` | dual-token | `courseLiveSessions.start` | course Live Sessions start. |
| `courseLiveSessions` | `end` | `POST /backend/v3/api/course_live_sessions/{liveSessionId}/end` | dual-token | `courseLiveSessions.end` | course Live Sessions end. |
| `courseLiveSessions` | `cancel` | `POST /backend/v3/api/course_live_sessions/{liveSessionId}/cancel` | dual-token | `courseLiveSessions.cancel` | course Live Sessions cancel. |
| `courseLiveSessions.replay` | `create` | `POST /backend/v3/api/course_live_sessions/{liveSessionId}/replay` | dual-token | `courseLiveSessions.replay.create` | course Live Sessions replay create. |
| `courseLiveSessions.replay` | `publish` | `POST /backend/v3/api/course_live_sessions/{liveSessionId}/replay/publish` | dual-token | `courseLiveSessions.replay.publish` | course Live Sessions replay publish. |
| `courseEnrollments` | `list` | `GET /backend/v3/api/course_enrollments` | dual-token | `courseEnrollments.list` | course Enrollments list. |
| `courseEnrollments` | `create` | `POST /backend/v3/api/course_enrollments/grants` | dual-token | `courseEnrollments.create` | course Enrollments create. |
| `courseEnrollments` | `revoke` | `POST /backend/v3/api/course_enrollments/{enrollmentId}/revoke` | dual-token | `courseEnrollments.revoke` | course Enrollments revoke. |
| `courseProgress` | `list` | `GET /backend/v3/api/course_progress` | dual-token | `courseProgress.list` | course Progress list. |
| `courseProgress` | `retrieve` | `GET /backend/v3/api/course_enrollments/{enrollmentId}/progress` | dual-token | `courseProgress.retrieve` | course Progress retrieve. |
| `courseLessonProgress` | `update` | `PATCH /backend/v3/api/course_lesson_progress/{lessonProgressId}` | dual-token | `courseLessonProgress.update` | course Lesson Progress update. |
| `courseReactions` | `list` | `GET /backend/v3/api/course_reactions` | dual-token | `courseReactions.list` | course Reactions list. |
| `courseApplications` | `list` | `GET /backend/v3/api/course_applications` | dual-token | `courseApplications.list` | course Applications list. |
| `courseApplications` | `retrieve` | `GET /backend/v3/api/course_applications/{applicationId}` | dual-token | `courseApplications.retrieve` | course Applications retrieve. |
| `courseApplications` | `update` | `PATCH /backend/v3/api/course_applications/{applicationId}/review` | dual-token | `courseApplications.update` | course Applications update. |
| `courseApplications` | `convert` | `POST /backend/v3/api/course_applications/{applicationId}/convert` | dual-token | `courseApplications.convert` | course Applications convert. |
| `courseReports.overview` | `retrieve` | `GET /backend/v3/api/course_reports/overview` | dual-token | `courseReports.overview.retrieve` | course Reports overview retrieve. |
| `courseReports.learning` | `list` | `GET /backend/v3/api/course_reports/learning` | dual-token | `courseReports.learning.list` | course Reports learning list. |
| `courseReports.liveSessions` | `list` | `GET /backend/v3/api/course_reports/live_sessions` | dual-token | `courseReports.liveSessions.list` | course Reports live Sessions list. |
| `courseAuditLogs` | `list` | `GET /backend/v3/api/course_audit_logs` | dual-token | `courseAuditLogs.list` | course Audit Logs list. |
| `courseAuditLogs` | `retrieve` | `GET /backend/v3/api/course_audit_logs/{auditLogId}` | dual-token | `courseAuditLogs.retrieve` | course Audit Logs retrieve. |
| `courseReviews` | `list` | `GET /backend/v3/api/course_reviews` | dual-token | `courseReviews.list` | course Reviews list. |
| `courseReviews` | `list` | `GET /backend/v3/api/course_reviews/stats` | dual-token | `courseReviews.list` | course Reviews stats. |
| `courseReviews` | `retrieve` | `GET /backend/v3/api/course_reviews/{courseId}` | dual-token | `courseReviews.retrieve` | course Reviews retrieve. |
| `courseReviews` | `review` | `POST /backend/v3/api/course_reviews/{courseId}/review` | dual-token | `courseReviews.review` | course Reviews review. |
| `courses` | `offline` | `POST /backend/v3/api/courses/{courseId}/offline` | dual-token | `courses.offline` | courses offline. |

### Language Packages

| Language | Package | Install | Workspace | Status |
| --- | --- | --- | --- | --- |
| TypeScript | `@sdkwork/course-backend-sdk` | `npm install @sdkwork/course-backend-sdk` | `sdkwork-course-backend-sdk-typescript` | materialized |

### Dependency SDKs

No dependency SDKs declared (`sdkDependencies: []`).

### Agent And Machine Entrypoints

- [AGENTS.md](AGENTS.md) — agent integration guide
- [sdk-capabilities.json](sdk-capabilities.json) — machine-readable capability index
- [course-backend-sdk-integration/SKILL.md](skills/course-backend-sdk-integration/SKILL.md) — integration skill (declared in [skills/README.md](skills/README.md))
- Generated language READMEs: `sdkwork-course-backend-sdk-typescript/generated/server-openapi/README.md`

### Regenerate And Verify

Run from the repository root:

```bash
node ../sdkwork-specs/tools/sync-sdk-docs.mjs --repo .
node ../sdkwork-specs/tools/check-sdk-docs-standard.mjs --repo .
```

### License

`AGPL-3.0-or-later` — see repository [LICENSE](../../LICENSE).
<!-- sdkwork:sdk-docs:end -->
