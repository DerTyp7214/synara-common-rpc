package dev.dertyp.data

import dev.dertyp.PlatformDate
import dev.dertyp.rpc.annotations.FieldDoc
import dev.dertyp.rpc.annotations.ModelDoc
import dev.dertyp.serializers.DateSerializer
import kotlinx.serialization.Serializable

@Serializable
@ModelDoc("Who may sign in with username and password.")
enum class PasswordLogin {
    @FieldDoc("Every user.")
    EVERYONE,
    @FieldDoc("Only admins. Other users are refused after entering their correct password.")
    ADMINS,
    @FieldDoc("Nobody.")
    OFF
}

@Serializable
@ModelDoc("The ways to sign in that a server offers.")
data class LoginOptions(
    @FieldDoc("Who may sign in with username and password.")
    val passwordLogin: PasswordLogin,
    @FieldDoc("The sign-in through an OpenID Connect provider. Null when the server does not offer it.")
    val oidc: OidcOption? = null,
)

@Serializable
@ModelDoc("The sign-in through an OpenID Connect provider.")
data class OidcOption(
    @FieldDoc("The name of the sign-in to show on its button.")
    val label: String,
)

@Serializable
@ModelDoc("Request payload for starting a sign-in through the OpenID Connect provider.")
data class OidcLoginRequest(
    @FieldDoc(
        "The address the browser returns to, without query and fragment and with at most 512 characters. Allowed " +
            "are the web admin address of the server, `synara://auth/oidc`, and `http://127.0.0.1` or `http://[::1]` with any port and a path."
    )
    val redirectUri: String,
    @FieldDoc("The PKCE code challenge of the client: the SHA-256 hash of its code verifier as base64url without padding.")
    val codeChallenge: String,
    @FieldDoc(
        "A random value of the client with 1 to 512 characters. It comes back unchanged in the redirect address, and " +
            "the client must refuse an answer with another value."
    )
    val state: String,
)

@Serializable
@ModelDoc("A started sign-in through the OpenID Connect provider.")
data class OidcLoginStart(
    @FieldDoc("The address to open in the browser of the user.")
    val authorizationUrl: String,
    @Serializable(with = DateSerializer::class)
    @FieldDoc("Timestamp of when the started sign-in expires.")
    val expiresAt: PlatformDate,
)

@Serializable
@ModelDoc("Request payload for completing a sign-in through the OpenID Connect provider.")
data class OidcLoginCompletion(
    @FieldDoc("The code from the redirect address.")
    val code: String,
    @FieldDoc("The PKCE code verifier that belongs to the code challenge of the started sign-in.")
    val codeVerifier: String,
)
