use axum::extract::State;

use crate::{
	courses::*,
	http::{ApiJson, ApiPath, ApiResponse, AppResult, CurrentUser},
	state::AppState,
	users::UserId,
};

pub async fn get_courses(
	State(state): State<AppState>,
	CurrentUser(current_user): CurrentUser,
) -> AppResult<ApiResponse> {
	let courses = state.courses.list_for_user(&current_user).await?;

	Ok(ApiResponse::Ok().data(courses))
}

pub async fn get_course(
	State(state): State<AppState>,
	CurrentUser(current_user): CurrentUser,
	ApiPath(course_id): ApiPath<CourseId>,
) -> AppResult<ApiResponse> {
	let course = state.courses.get_one(&current_user, &course_id).await?;

	Ok(ApiResponse::Ok().data(course))
}

pub async fn create_course(
	State(state): State<AppState>,
	CurrentUser(current_user): CurrentUser,
	ApiJson(input): ApiJson<CreateCourseDto>,
) -> AppResult<ApiResponse> {
	let course = state.courses.create(&current_user, input).await?;
	let members = state
		.courses
		.list_members(&current_user, &course.id)
		.await?;

	let view = CourseView::from((&course, &members));

	Ok(ApiResponse::Created().data(view))
}

pub async fn delete_course(
	State(state): State<AppState>,
	CurrentUser(current_user): CurrentUser,
	ApiPath(course_id): ApiPath<CourseId>,
) -> AppResult<ApiResponse> {
	state.courses.soft_delete(&current_user, &course_id).await?;

	Ok(ApiResponse::Ok().message("Curso eliminado correctamente"))
}

pub async fn list_members(
	State(state): State<AppState>,
	CurrentUser(current_user): CurrentUser,
	ApiPath(course_id): ApiPath<CourseId>,
) -> AppResult<ApiResponse> {
	let members = state
		.courses
		.list_members(&current_user, &course_id)
		.await?;

	Ok(ApiResponse::Ok().data(members))
}

pub async fn add_member(
	State(state): State<AppState>,
	CurrentUser(current_user): CurrentUser,
	ApiPath(course_id): ApiPath<CourseId>,
	ApiJson(input): ApiJson<AddCourseMemberDto>,
) -> AppResult<ApiResponse> {
	state
		.courses
		.add_member(&current_user, &course_id, input)
		.await?;

	Ok(ApiResponse::Ok().message("Miembro agregado al curso correctamente"))
}

pub async fn remove_member(
	State(state): State<AppState>,
	CurrentUser(current_user): CurrentUser,
	ApiPath((course_id, user_id)): ApiPath<(CourseId, UserId)>,
) -> AppResult<ApiResponse> {
	state
		.courses
		.remove_member(&current_user, &course_id, &user_id)
		.await?;

	Ok(ApiResponse::Ok().message("Miembro eliminado del curso correctamente"))
}
