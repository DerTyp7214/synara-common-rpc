@file:UseContextualSerialization(PlatformUUID::class)

package dev.dertyp.data

import dev.dertyp.PlatformUUID
import dev.dertyp.rpc.annotations.FieldDoc
import dev.dertyp.rpc.annotations.ModelDoc
import kotlinx.serialization.Serializable
import kotlinx.serialization.UseContextualSerialization

@Serializable
@ModelDoc("Whether the user can create a new friend quiz right now.")
enum class QuizAvailabilityStatus {
    @FieldDoc("A new quiz can be created.")
    AVAILABLE,

    @FieldDoc("An administrator turned friend quizzes off on this server.")
    DISABLED,

    @FieldDoc("The server is not connected to a reverse proxy, so friends cannot reach a quiz.")
    NO_PROXY,

    @FieldDoc("The reverse proxy does not use TLS, so the quiz web page cannot reach it.")
    PROXY_NOT_TLS,

    @FieldDoc("The user already has the maximum number of active quizzes.")
    LIMIT_REACHED
}

@Serializable
@ModelDoc("Whether the user can create a friend quiz, together with the number of active quizzes and the limit.")
data class QuizAvailability(
    @FieldDoc("Whether a new quiz can be created, or the reason it cannot.")
    val status: QuizAvailabilityStatus,
    @FieldDoc("Number of quizzes of the user that are neither ended nor expired.")
    val activeCount: Int,
    @FieldDoc("Maximum number of active quizzes a user may have at the same time.")
    val maxActive: Int,
)

@Serializable
@ModelDoc("The kinds of questions a friend quiz can ask about the listening of its creator.")
enum class QuizQuestionType {
    @FieldDoc("Which artist was listened to the most in the period.")
    TOP_ARTIST,

    @FieldDoc("Which song was listened to the most in the period.")
    SONG_OF_PERIOD,

    @FieldDoc("Name the song from a short audio clip.")
    NAME_THAT_SONG,

    @FieldDoc("Which of two songs or artists was listened to more.")
    PLAYED_MORE,

    @FieldDoc("At which time of day most listening happened.")
    LISTEN_TIME_OF_DAY,

    @FieldDoc("Which artist first heard in the period was listened to the most.")
    BIGGEST_DISCOVERY,

    @FieldDoc("Roughly how many minutes were listened in the period.")
    MINUTES_LISTENED
}

@Serializable
@ModelDoc("The settings of a new friend quiz.")
data class CreateQuizRequest(
    @FieldDoc("Title shown to the friends who play the quiz, 1 to 100 characters.")
    val title: String,
    @FieldDoc("The name of the creator as the friends see it, 1 to 50 characters.")
    val displayName: String,
    @FieldDoc("The listening period the questions are about.")
    val period: StatsPeriod,
    @FieldDoc("IANA timezone for period boundaries and the time of day, e.g. Europe/Berlin. Invalid or blank falls back to UTC.")
    val timezone: String,
    @FieldDoc("The kinds of questions to include. Kinds without enough listening in the period are left out.")
    val questionTypes: List<QuizQuestionType>,
    @FieldDoc("Length of each audio clip in seconds, one of 8, 12 or 15. It is also the time limit per question.")
    val clipSeconds: Int,
    @FieldDoc("Number of days the quiz stays playable, one of 7, 30 or 90.")
    val expiryDays: Int,
)

@Serializable
@ModelDoc("The steps of building a friend quiz, in the order they run.")
enum class QuizBuildStep {
    @FieldDoc("Choosing the questions and their answer options.")
    PICKING_QUESTIONS,

    @FieldDoc("Cutting the audio clips. Progress counts the finished clips.")
    CUTTING_CLIPS,

    @FieldDoc("Encrypting the quiz.")
    ENCRYPTING,

    @FieldDoc("The quiz is stored and the link is ready.")
    SAVED
}

@Serializable
@ModelDoc("Progress of building a friend quiz. The last update has the step SAVED and carries the link.")
data class QuizBuildProgress(
    @FieldDoc("The step that is running.")
    val step: QuizBuildStep,
    @FieldDoc("Number of finished items within the step, e.g. cut clips.")
    val current: Int = 0,
    @FieldDoc("Total number of items within the step, or 0 if the step has no countable items.")
    val total: Int = 0,
    @FieldDoc("The link to share, set only when the step is SAVED.")
    val link: QuizLink? = null,
)

@Serializable
@ModelDoc(
    "The shareable link of a friend quiz together with the parts it encodes. Anyone with the link can play the quiz, " +
        "so it should only be shared with friends."
)
data class QuizLink(
    @FieldDoc("The full link that opens the quiz web page.")
    val url: String,
    @FieldDoc("Host name of the reverse proxy the friends connect to.")
    val proxyHost: String,
    @FieldDoc("Port of the reverse proxy.")
    val proxyPort: Int,
    @FieldDoc("Whether the reverse proxy is reached over TLS.")
    val tls: Boolean,
    @FieldDoc("The id of this server at the reverse proxy.")
    val instanceId: String,
    @FieldDoc("The id of the quiz as 32 lowercase hexadecimal characters.")
    val quizId: String,
    @FieldDoc("The key that unlocks the quiz, as base64url without padding.")
    val key: String,
)

@Serializable
@ModelDoc("Whether a friend quiz can still be played.")
enum class QuizStatus {
    @FieldDoc("Friends can play the quiz.")
    ACTIVE,

    @FieldDoc("The creator ended the quiz before it expired.")
    ENDED,

    @FieldDoc("The quiz passed its expiry date.")
    EXPIRED
}

@Serializable
@ModelDoc("Overview of a friend quiz of the user.")
data class QuizSummary(
    @FieldDoc("The id of the quiz as 32 lowercase hexadecimal characters.")
    val id: String,
    @FieldDoc("Title shown to the friends.")
    val title: String,
    @FieldDoc("The name of the creator as the friends see it.")
    val displayName: String,
    @FieldDoc("When the quiz was created (epoch milliseconds).")
    val createdAt: Long,
    @FieldDoc("When the quiz stops being playable (epoch milliseconds).")
    val expiresAt: Long,
    @FieldDoc("When the creator ended the quiz (epoch milliseconds), or null if it was not ended.")
    val endedAt: Long?,
    @FieldDoc("Whether the quiz can still be played.")
    val status: QuizStatus,
    @FieldDoc("Number of questions in the quiz.")
    val questionCount: Int,
    @FieldDoc("Length of each audio clip and time limit per question in seconds.")
    val clipSeconds: Int,
    @FieldDoc("Number of results friends submitted.")
    val playedCount: Int,
    @FieldDoc("The highest score among the results, or null if nobody played yet.")
    val topScore: Int?,
    @FieldDoc("Number of results the creator has not marked as seen.")
    val unseenCount: Int,
    @FieldDoc("The name of the friend with the highest score, or null if nobody played yet. On a tie the earliest result wins.")
    val topScorer: String? = null,
    @FieldDoc("The names of the friends of the last 3 results, newest first.")
    val recentPlayers: List<String> = emptyList(),
    @FieldDoc("The newest result, or null if nobody played yet.")
    val latestResult: QuizResultPreview? = null,
    @FieldDoc("Size of the stored quiz with its clips and covers in bytes, or 0 once it was deleted after the quiz ended or expired.")
    val bundleSize: Long = 0,
)

@Serializable
@ModelDoc("A short view of a result a friend submitted.")
data class QuizResultPreview(
    @FieldDoc("The name the friend entered.")
    val name: String,
    @FieldDoc("Total points.")
    val score: Int,
    @FieldDoc("When the result was submitted (epoch milliseconds).")
    val playedAt: Long,
)

@Serializable
@ModelDoc(
    "The most questions and the largest download a friend quiz with the given settings can have. " +
        "A built quiz can be smaller because kinds of questions without enough listening are left out."
)
data class QuizEstimate(
    @FieldDoc("The highest number of questions.")
    val questionCount: Int,
    @FieldDoc("The largest size of the quiz download in bytes, including the audio clips and covers.")
    val bytes: Long,
)

@Serializable
@ModelDoc("A question of a friend quiz as the creator sees it.")
data class QuizQuestion(
    @FieldDoc("The kind of question.")
    val type: QuizQuestionType,
    @FieldDoc("The question text shown to the friends.")
    val prompt: String,
    @FieldDoc("The versions of the question. Each friend gets one of them, picked at random when the quiz starts.")
    val variants: List<QuizQuestionVariant>,
)

@Serializable
@ModelDoc("One version of a friend quiz question with its own answer options.")
data class QuizQuestionVariant(
    @FieldDoc("The answer options of this version. Friends may see them in a different order.")
    val options: List<String>,
    @FieldDoc("Index of the correct option.")
    val correctOption: Int,
)

@Serializable
@ModelDoc("The answer of a friend to a single question.")
data class QuizAnswer(
    @FieldDoc("Index of the question version the friend played.")
    val variant: Int,
    @FieldDoc("Index of the picked option in that version, or -1 if the time ran out.")
    val option: Int,
    @FieldDoc("Milliseconds the friend took to answer.")
    val ms: Long,
    @FieldDoc("Points awarded for the answer.")
    val points: Int,
)

@Serializable
@ModelDoc("A result a friend submitted after playing a quiz.")
data class QuizResult(
    @FieldDoc("The id of the result.")
    val id: PlatformUUID,
    @FieldDoc("The name the friend entered.")
    val name: String,
    @FieldDoc("Total points.")
    val score: Int,
    @FieldDoc("Number of correctly answered questions.")
    val rightCount: Int,
    @FieldDoc("When the result was submitted (epoch milliseconds).")
    val playedAt: Long,
    @FieldDoc("Whether the creator marked the result as seen.")
    val seen: Boolean,
    @FieldDoc("The answers in question order.")
    val answers: List<QuizAnswer>,
)

@Serializable
@ModelDoc("A friend quiz of the user with its questions and the results of the friends who played it.")
data class QuizDetails(
    @FieldDoc("Overview of the quiz.")
    val summary: QuizSummary,
    @FieldDoc("The listening period the questions are about.")
    val period: StatsPeriod,
    @FieldDoc("The questions in the order they are asked.")
    val questions: List<QuizQuestion>,
    @FieldDoc("The submitted results, newest first.")
    val results: List<QuizResult>,
)
