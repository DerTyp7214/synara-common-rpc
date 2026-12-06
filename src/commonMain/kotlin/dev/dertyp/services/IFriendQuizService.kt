package dev.dertyp.services

import dev.dertyp.data.CreateQuizRequest
import dev.dertyp.data.QuizAvailability
import dev.dertyp.data.QuizBuildProgress
import dev.dertyp.data.QuizDetails
import dev.dertyp.data.QuizEstimate
import dev.dertyp.data.QuizLink
import dev.dertyp.data.QuizQuestionType
import dev.dertyp.data.QuizSummary
import dev.dertyp.rpc.annotations.RestGet
import dev.dertyp.rpc.annotations.RestPath
import dev.dertyp.rpc.annotations.RpcDoc
import dev.dertyp.rpc.annotations.RpcParamDoc
import kotlinx.coroutines.flow.Flow
import kotlinx.rpc.annotations.Rpc

@Rpc
@RpcDoc(
    "Friend quizzes built from the listening of the user. A quiz asks friends about the top artists, songs and listening habits of the user " +
        "in a period and plays short clips of the songs. Friends open the quiz through a link in the browser without an account, and their " +
        "results are stored for the user. Quizzes are private to the user who created them and stop being playable when they expire or are ended."
)
interface IFriendQuizService {
    @RestGet
    @RestPath("availability")
    @RpcDoc("Tell whether the user can create a new quiz right now, together with the number of active quizzes and the limit.")
    suspend fun quizAvailability(): QuizAvailability

    @RestGet
    @RestPath("estimate")
    @RpcDoc(
        "Estimate the most questions and the largest download a quiz with these settings can have, without reading any listening. " +
            "A built quiz can have fewer questions and be smaller when the period holds too little listening for some kinds of questions. " +
            "An empty list of question kinds gives 0 questions and 0 bytes. An invalid clip length fails with an IllegalArgumentException.",
        errors = ["IllegalArgumentException"]
    )
    suspend fun estimateQuiz(
        @RpcParamDoc("The kinds of questions to include.") questionTypes: List<QuizQuestionType>,
        @RpcParamDoc("Length of each audio clip in seconds, one of 8, 12 or 15.") clipSeconds: Int,
    ): QuizEstimate

    @RpcDoc(
        "Build a new quiz and report the progress of each step. The last update has the step SAVED and carries the link to share. " +
            "If no quiz can be created, the call fails with an IllegalStateException whose message is the QuizAvailabilityStatus that " +
            "blocks it, or NOT_ENOUGH_LISTENING when the period holds too little listening for at least 5 questions. Invalid settings fail " +
            "with an IllegalArgumentException.",
        errors = ["IllegalStateException", "IllegalArgumentException"]
    )
    fun createQuiz(
        @RpcParamDoc("The settings of the new quiz.") request: CreateQuizRequest
    ): Flow<QuizBuildProgress>

    @RpcDoc("Read every quiz of the user, newest first, including ended and expired ones.")
    suspend fun listQuizzes(): List<QuizSummary>

    @RpcDoc("Read the shareable link of a quiz. Returns null if the quiz does not exist, belongs to another user or can no longer be played.")
    suspend fun getQuizLink(
        @RpcParamDoc("The id of the quiz as 32 lowercase hexadecimal characters.") quizId: String
    ): QuizLink?

    @RpcDoc("Read a quiz with its questions and the results of the friends who played it. Returns null if the quiz does not exist or belongs to another user.")
    suspend fun getQuiz(
        @RpcParamDoc("The id of the quiz as 32 lowercase hexadecimal characters.") quizId: String
    ): QuizDetails?

    @RpcDoc("Mark every result of a quiz as seen. Returns false if the quiz does not exist or belongs to another user.")
    suspend fun markResultsSeen(
        @RpcParamDoc("The id of the quiz as 32 lowercase hexadecimal characters.") quizId: String
    ): Boolean

    @RpcDoc(
        "End a quiz before it expires. Friends can no longer play it, while its questions and results stay readable. " +
            "Returns false if the quiz does not exist or belongs to another user."
    )
    suspend fun endQuiz(
        @RpcParamDoc("The id of the quiz as 32 lowercase hexadecimal characters.") quizId: String
    ): Boolean

    @RpcDoc("Delete a quiz together with all its results. Returns false if the quiz does not exist or belongs to another user.")
    suspend fun deleteQuiz(
        @RpcParamDoc("The id of the quiz as 32 lowercase hexadecimal characters.") quizId: String
    ): Boolean
}
