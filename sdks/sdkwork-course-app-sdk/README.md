# SDKWork Course App SDK

This SDK family is generated from the `sdkwork-course-app-api` authority
contract for `/app/v3/api`.

## Contract

- SDK family: `sdkwork-course-app-sdk`
- API authority: `sdkwork-course-app-api`
- API prefix: `/app/v3/api`
- Audience: app, desktop, mobile, H5, and user-facing clients
- Package: `@sdkwork/course-app-sdk`
- Generated language: TypeScript
- OpenAPI authority: `openapi/sdkwork-course-app-api.openapi.yaml`
- Generator input: `openapi/sdkwork-course-app-api.sdkgen.yaml`
- Owner-only operations: `41`
- Generated resource classes: `17`
- SDK dependencies: `[]`

Clients call generated resource methods for course categories, courses,
offerings, enrollments, sections, lessons, lesson resources, live sessions,
progress, comments, engagement, reactions, and author applications. Auth tokens are
supplied through generated SDK auth/bootstrap APIs; clients must not send
`X-Request-Id`.

## Generation

Run from the `sdkwork-course` repository root:

```powershell
powershell -ExecutionPolicy Bypass -File .\sdks\sdkwork-course-app-sdk\bin\generate-sdk.ps1 -Languages typescript
```

The wrapper calls `../sdkwork-sdk-generator/bin/sdkgen.js`
from `@sdkwork/sdk-generator` version `1.0.0` with `--standard-profile sdkwork-v3`.

Generated output:

- TypeScript workspace: `sdkwork-course-app-sdk-typescript`
- Transport root: `sdkwork-course-app-sdk-typescript/generated/server-openapi`

Do not hand-edit files under `generated/server-openapi`. Fix the OpenAPI
authority or generator input, then regenerate.

## Verification

```powershell
node --test scripts/course-workspace-boundary.test.mjs
powershell -ExecutionPolicy Bypass -File .\sdks\sdkwork-course-app-sdk\bin\generate-sdk.ps1 -Languages typescript
node .\sdks\sdkwork-course-app-sdk\sdkwork-course-app-sdk-typescript\generated\server-openapi\bin\publish-core.mjs --language typescript --project-dir .\sdks\sdkwork-course-app-sdk\sdkwork-course-app-sdk-typescript\generated\server-openapi --action check
node .\sdks\sdkwork-course-app-sdk\sdkwork-course-app-sdk-typescript\generated\server-openapi\bin\publish-core.mjs --language typescript --project-dir .\sdks\sdkwork-course-app-sdk\sdkwork-course-app-sdk-typescript\generated\server-openapi --action build
```

## SDKWork Documentation Contract

Domain: content
Capability: course
Package type: sdk-family
Status: standard

### Public API

Public exports are declared in `specs/component.spec.json` under `contracts.publicExports`.

### Required SDK Surface

- `SdkworkAppClient`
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
- `powershell -ExecutionPolicy Bypass -File sdks/sdkwork-course-app-sdk/bin/generate-sdk.ps1 -Languages typescript`
- `node sdks/sdkwork-course-app-sdk/sdkwork-course-app-sdk-typescript/generated/server-openapi/bin/publish-core.mjs --language typescript --project-dir sdks/sdkwork-course-app-sdk/sdkwork-course-app-sdk-typescript/generated/server-openapi --action check`
- `node sdks/sdkwork-course-app-sdk/sdkwork-course-app-sdk-typescript/generated/server-openapi/bin/publish-core.mjs --language typescript --project-dir sdks/sdkwork-course-app-sdk/sdkwork-course-app-sdk-typescript/generated/server-openapi --action build`

### Owner And Status

Owner and lifecycle status are tracked in `specs/component.spec.json`.

<!-- sdkwork:sdk-docs:start -->
<!-- sdkwork-docs:hash=b7b422ea869056b9b712899af93dcb5d1d293b2a02e8efc66a9061c23e4408d6 template=1 -->
## SDK Capability Reference (Generated)

> Generated from `sdk-manifest.json`, `specs/component.spec.json`, and the family OpenAPI contract by `sdkwork-specs/tools/sync-sdk-docs.mjs`. Do not edit this block by hand; run the sync command after regenerating the SDK.

### Contract

| Fact | Value |
| --- | --- |
| Title | SDKWork Course App API SDK |
| SDK family | `sdkwork-course-app-sdk` |
| SDK owner | `sdkwork-course` |
| API authority | `sdkwork-course-app-api` |
| Surface | `app-api` |
| API prefix | `/app/v3/api` |
| Protocol | `http-openapi` |
| Auth | anonymous, dual-token |
| Primary client | `SdkworkAppClient` |
| License | `AGPL-3.0-or-later` |

### Resource Operations

| Resource | Action | HTTP | Auth | Call path | Summary |
| --- | --- | --- | --- | --- | --- |
| `courseCategories` | `list` | `GET /app/v3/api/course_categories` | dual-token | `courseCategories.list` | course Categories list. |
| `courseCategories` | `retrieve` | `GET /app/v3/api/course_categories/{categoryId}` | dual-token | `courseCategories.retrieve` | course Categories retrieve. |
| `courses` | `list` | `GET /app/v3/api/courses` | dual-token | `courses.list` | courses list. |
| `courses` | `retrieve` | `GET /app/v3/api/courses/{courseId}` | dual-token | `courses.retrieve` | courses retrieve. |
| `courseOfferings` | `list` | `GET /app/v3/api/courses/{courseId}/offerings` | dual-token | `courseOfferings.list` | course Offerings list. |
| `courseOfferings` | `retrieve` | `GET /app/v3/api/course_offerings/{offeringId}` | dual-token | `courseOfferings.retrieve` | course Offerings retrieve. |
| `courseEnrollments` | `create` | `POST /app/v3/api/course_offerings/{offeringId}/enrollments` | dual-token | `courseEnrollments.create` | course Enrollments create. |
| `courseEnrollments.current` | `list` | `GET /app/v3/api/course_enrollments` | dual-token | `courseEnrollments.current.list` | course Enrollments current list. |
| `courseEnrollments` | `retrieve` | `GET /app/v3/api/course_enrollments/{enrollmentId}` | dual-token | `courseEnrollments.retrieve` | course Enrollments retrieve. |
| `courseEnrollments` | `delete` | `DELETE /app/v3/api/course_enrollments/{enrollmentId}` | dual-token | `courseEnrollments.delete` | course Enrollments delete. |
| `courseSections` | `list` | `GET /app/v3/api/courses/{courseId}/sections` | dual-token | `courseSections.list` | course Sections list. |
| `courseLessons` | `list` | `GET /app/v3/api/courses/{courseId}/lessons` | dual-token | `courseLessons.list` | course Lessons list. |
| `courseLessons` | `retrieve` | `GET /app/v3/api/course_lessons/{lessonId}` | dual-token | `courseLessons.retrieve` | course Lessons retrieve. |
| `courseLessonResources` | `list` | `GET /app/v3/api/course_lessons/{lessonId}/resources` | dual-token | `courseLessonResources.list` | course Lesson Resources list. |
| `courseProgress` | `retrieve` | `GET /app/v3/api/course_enrollments/{enrollmentId}/progress` | dual-token | `courseProgress.retrieve` | course Progress retrieve. |
| `courseLessonProgress` | `update` | `PATCH /app/v3/api/course_lessons/{lessonId}/progress` | dual-token | `courseLessonProgress.update` | course Lesson Progress update. |
| `courseLessonProgress.watchPositions` | `update` | `PATCH /app/v3/api/course_lessons/{lessonId}/watch_position` | dual-token | `courseLessonProgress.watchPositions.update` | course Lesson Progress watch Positions update. |
| `courseLiveSessions` | `list` | `GET /app/v3/api/course_live_sessions` | dual-token | `courseLiveSessions.list` | course Live Sessions list. |
| `courseLiveSessions` | `retrieve` | `GET /app/v3/api/course_live_sessions/{liveSessionId}` | dual-token | `courseLiveSessions.retrieve` | course Live Sessions retrieve. |
| `courseLiveSessions` | `join` | `POST /app/v3/api/course_live_sessions/{liveSessionId}/join` | dual-token | `courseLiveSessions.join` | course Live Sessions join. |
| `courseLiveSessions` | `heartbeat` | `POST /app/v3/api/course_live_sessions/{liveSessionId}/heartbeat` | dual-token | `courseLiveSessions.heartbeat` | course Live Sessions heartbeat. |
| `courseLiveSessions` | `leave` | `POST /app/v3/api/course_live_sessions/{liveSessionId}/leave` | dual-token | `courseLiveSessions.leave` | course Live Sessions leave. |
| `courseLiveSessions.replay` | `retrieve` | `GET /app/v3/api/course_live_sessions/{liveSessionId}/replay` | dual-token | `courseLiveSessions.replay.retrieve` | course Live Sessions replay retrieve. |
| `courseEngagement` | `retrieve` | `GET /app/v3/api/courses/{courseId}/engagement` | dual-token | `courseEngagement.retrieve` | course Engagement retrieve. |
| `courseReactions` | `update` | `PUT /app/v3/api/course_reactions` | dual-token | `courseReactions.update` | course Reactions update. |
| `courseReactions` | `delete` | `DELETE /app/v3/api/course_reactions/{reactionId}` | dual-token | `courseReactions.delete` | course Reactions delete. |
| `courseApplications.current` | `list` | `GET /app/v3/api/course_applications` | dual-token | `courseApplications.current.list` | course Applications current list. |
| `courseApplications` | `create` | `POST /app/v3/api/course_applications` | dual-token | `courseApplications.create` | course Applications create. |
| `courseApplications` | `retrieve` | `GET /app/v3/api/course_applications/{applicationId}` | dual-token | `courseApplications.retrieve` | course Applications retrieve. |
| `courseCurriculum` | `retrieve` | `GET /app/v3/api/courses/{courseId}/curriculum` | dual-token | `courseCurriculum.retrieve` | course Curriculum retrieve. |
| `courseCollectionItems` | `list` | `GET /app/v3/api/courses/{courseId}/items` | dual-token | `courseCollectionItems.list` | course Collection Items list. |
| `studioCourses` | `list` | `GET /app/v3/api/studio/courses` | dual-token | `studioCourses.list` | studio Courses list. |
| `studioCourses` | `create` | `POST /app/v3/api/studio/courses` | dual-token | `studioCourses.create` | studio Courses create. |
| `studioCourses` | `retrieve` | `GET /app/v3/api/studio/courses/{courseId}` | dual-token | `studioCourses.retrieve` | studio Courses retrieve. |
| `studioCourses` | `update` | `PUT /app/v3/api/studio/courses/{courseId}` | dual-token | `studioCourses.update` | studio Courses update. |
| `studioCourses` | `delete` | `DELETE /app/v3/api/studio/courses/{courseId}` | dual-token | `studioCourses.delete` | studio Courses delete. |
| `studioCourses` | `submit` | `POST /app/v3/api/studio/courses/{courseId}/submit` | dual-token | `studioCourses.submit` | studio Courses submit. |
| `studioCourses` | `withdraw` | `POST /app/v3/api/studio/courses/{courseId}/withdraw` | dual-token | `studioCourses.withdraw` | studio Courses withdraw. |
| `courseEntitlements` | `grant` | `POST /app/v3/api/course_entitlements/grant` | anonymous | `courseEntitlements.grant` | course Entitlements grant. |
| `questionBankQuestions` | `list` | `GET /app/v3/api/question_bank/questions` | dual-token | `questionBankQuestions.list` | question Bank Questions list. |
| `questionBankQuestions` | `create` | `POST /app/v3/api/question_bank/questions` | dual-token | `questionBankQuestions.create` | question Bank Questions create. |
| `questionBankQuestions` | `retrieve` | `GET /app/v3/api/question_bank/questions/{questionId}` | dual-token | `questionBankQuestions.retrieve` | question Bank Questions retrieve. |
| `questionBankQuestions` | `update` | `PUT /app/v3/api/question_bank/questions/{questionId}` | dual-token | `questionBankQuestions.update` | question Bank Questions update. |
| `questionBankQuestions` | `delete` | `DELETE /app/v3/api/question_bank/questions/{questionId}` | dual-token | `questionBankQuestions.delete` | question Bank Questions delete. |
| `questionBankQuestions` | `import` | `POST /app/v3/api/question_bank/questions/import` | dual-token | `questionBankQuestions.import` | question Bank Questions import. |
| `questionBankQuestions` | `batchUpdate` | `POST /app/v3/api/question_bank/questions/batch_update` | dual-token | `questionBankQuestions.batchUpdate` | question Bank Questions batch Update. |
| `questionBankQuestions` | `batchDelete` | `POST /app/v3/api/question_bank/questions/batch_delete` | dual-token | `questionBankQuestions.batchDelete` | question Bank Questions batch Delete. |
| `questionBankTaxonomy` | `retrieve` | `GET /app/v3/api/question_bank/taxonomy` | dual-token | `questionBankTaxonomy.retrieve` | question Bank Taxonomy retrieve. |
| `questionBankPapers` | `list` | `GET /app/v3/api/question_bank/papers` | dual-token | `questionBankPapers.list` | question Bank Papers list. |
| `questionBankPapers` | `create` | `POST /app/v3/api/question_bank/papers` | dual-token | `questionBankPapers.create` | question Bank Papers create. |
| `questionBankPapers` | `retrieve` | `GET /app/v3/api/question_bank/papers/{paperId}` | dual-token | `questionBankPapers.retrieve` | question Bank Papers retrieve. |
| `questionBankPapers` | `update` | `PUT /app/v3/api/question_bank/papers/{paperId}` | dual-token | `questionBankPapers.update` | question Bank Papers update. |
| `questionBankPapers` | `delete` | `DELETE /app/v3/api/question_bank/papers/{paperId}` | dual-token | `questionBankPapers.delete` | question Bank Papers delete. |
| `questionBankPapers` | `archive` | `POST /app/v3/api/question_bank/papers/{paperId}/archive` | dual-token | `questionBankPapers.archive` | question Bank Papers archive. |
| `questionBankHandouts` | `list` | `GET /app/v3/api/question_bank/handouts` | dual-token | `questionBankHandouts.list` | question Bank Handouts list. |
| `questionBankHandouts` | `create` | `POST /app/v3/api/question_bank/handouts` | dual-token | `questionBankHandouts.create` | question Bank Handouts create. |
| `questionBankHandouts` | `retrieve` | `GET /app/v3/api/question_bank/handouts/{handoutId}` | dual-token | `questionBankHandouts.retrieve` | question Bank Handouts retrieve. |
| `questionBankHandouts` | `update` | `PUT /app/v3/api/question_bank/handouts/{handoutId}` | dual-token | `questionBankHandouts.update` | question Bank Handouts update. |
| `questionBankHandouts` | `delete` | `DELETE /app/v3/api/question_bank/handouts/{handoutId}` | dual-token | `questionBankHandouts.delete` | question Bank Handouts delete. |

### Language Packages

| Language | Package | Install | Workspace | Status |
| --- | --- | --- | --- | --- |
| TypeScript | `@sdkwork/course-app-sdk` | `npm install @sdkwork/course-app-sdk` | `sdkwork-course-app-sdk-typescript` | materialized |

### Dependency SDKs

No dependency SDKs declared (`sdkDependencies: []`).

### Agent And Machine Entrypoints

- [AGENTS.md](AGENTS.md) — agent integration guide
- [sdk-capabilities.json](sdk-capabilities.json) — machine-readable capability index
- [course-app-sdk-integration/SKILL.md](skills/course-app-sdk-integration/SKILL.md) — integration skill (declared in [skills/README.md](skills/README.md))
- Generated language READMEs: `sdkwork-course-app-sdk-typescript/generated/server-openapi/README.md`

### Regenerate And Verify

Run from the repository root:

```bash
node ../sdkwork-specs/tools/sync-sdk-docs.mjs --repo .
node ../sdkwork-specs/tools/check-sdk-docs-standard.mjs --repo .
```

### License

`AGPL-3.0-or-later` — see repository [LICENSE](../../LICENSE).
<!-- sdkwork:sdk-docs:end -->
