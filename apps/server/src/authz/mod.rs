mod errors;
mod interceptor;
mod service;

pub use errors::AuthzError;
pub use interceptor::guard;
pub use service::AuthzService;

#[allow(dead_code)]
#[derive(Clone, Copy, Debug)]
pub enum AuthzAction {
	CourseList,
	CourseRead,
	CourseCreate,
	CourseDelete,
	CourseManageMembers,

	BankList,
	BankRead,
	BankCreate,
	BankUpdate,
	BankDelete,

	QuizReadManaged,
	QuizListManaged,
	QuizCreate,
	QuizUpdateManaged,
	QuizManageCollaborators,
	QuizJoinByCode,
	QuizViewAttemptResultByCode,
	QuizDeleteManaged,
	QuizCloseManaged,
	QuizPublishResultsManaged,
	QuizCloseAndPublishManaged,

	AttemptList,
	AttemptInitialize,
	AttemptSubmit,
	AttemptViewResultsManaged,
	AttemptViewWarnings,
	AttemptRecordWarning,

	UserListAdmin,
	UserListCollaboratorCandidates,
	UserManageRole,
}
