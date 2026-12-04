use axum::extract::State;

use crate::{
	courses::CourseId,
	http::{ApiJson, ApiPath, ApiResponse, AppResult, CurrentUser},
	quizzes::*,
	state::AppState,
};

pub async fn get_one(
	State(state): State<AppState>,
	CurrentUser(current_user): CurrentUser,
	ApiPath(quiz_id): ApiPath<QuizId>,
) -> AppResult<ApiResponse> {
	let quiz = state.quizzes.get_one(&current_user, &quiz_id).await?;

	Ok(ApiResponse::Ok().data(quiz))
}

pub async fn list_by_course(
	State(state): State<AppState>,
	CurrentUser(current_user): CurrentUser,
	ApiPath(course_id): ApiPath<CourseId>,
) -> AppResult<ApiResponse> {
	let quizzes = state
		.quizzes
		.list_by_course(&current_user, &course_id)
		.await?;

	Ok(ApiResponse::Ok().data(quizzes))
}

pub async fn create(
	State(state): State<AppState>,
	CurrentUser(current_user): CurrentUser,
	ApiJson(input): ApiJson<CreateQuizDto>,
) -> AppResult<ApiResponse> {
	let quiz = state.quizzes.create(&current_user, input).await?;

	Ok(ApiResponse::Created().data(quiz))
}

pub async fn update(
	State(state): State<AppState>,
	CurrentUser(current_user): CurrentUser,
	ApiPath(quiz_id): ApiPath<QuizId>,
	ApiJson(input): ApiJson<UpdateQuizDto>,
) -> AppResult<ApiResponse> {
	let quiz = state.quizzes.update(&current_user, &quiz_id, input).await?;

	Ok(ApiResponse::Ok().data(quiz))
}

pub async fn delete(
	State(state): State<AppState>,
	CurrentUser(current_user): CurrentUser,
	ApiPath(quiz_id): ApiPath<QuizId>,
) -> AppResult<ApiResponse> {
	state.quizzes.delete_quiz(&current_user, &quiz_id).await?;

	Ok(ApiResponse::Ok().message("Quiz eliminado correctamente"))
}

pub async fn close_and_publish(
	State(state): State<AppState>,
	CurrentUser(current_user): CurrentUser,
	ApiPath(quiz_id): ApiPath<QuizId>,
) -> AppResult<ApiResponse> {
	state
		.quizzes
		.close_and_publish_results(&current_user, &quiz_id)
		.await?;

	Ok(ApiResponse::Ok().message("Quiz finalizado y resultados publicados"))
}

pub async fn join_by_code(
	State(state): State<AppState>,
	ApiPath(code): ApiPath<String>,
) -> AppResult<ApiResponse> {
	let preview = state.quizzes.get_join_preview(&code).await?;

	Ok(ApiResponse::Ok().data(preview))
}
