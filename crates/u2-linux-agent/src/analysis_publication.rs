//! AnalysisSnapshot, RepositoryPublication, RepositoryConflict의 원 소유 경계.
//!
//! 실제 어댑터 동작과 업무 실행은 후속 U2 범위다.
//! 분석 저장 및 Drive·GitHub 게시 어댑터는 이 소유 경계에 연결된다.
