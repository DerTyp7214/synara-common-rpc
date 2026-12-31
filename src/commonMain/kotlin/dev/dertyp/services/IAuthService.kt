package dev.dertyp.services

import dev.dertyp.data.AuthenticationResponse
import dev.dertyp.data.LoginOptions
import dev.dertyp.data.OidcLoginCompletion
import dev.dertyp.data.OidcLoginRequest
import dev.dertyp.data.OidcLoginStart
import dev.dertyp.rpc.annotations.RpcDoc
import dev.dertyp.rpc.annotations.RpcParamDoc
import kotlinx.rpc.annotations.Rpc

@Rpc
@RpcDoc("Handles user login and session security.")
interface IAuthService {
    @RpcDoc("Logs in a user and returns JWT token.", errors = ["IllegalArgumentException", "IllegalStateException"])
    suspend fun authenticate(
        @RpcParamDoc("The username of the user.") username: String,
        @RpcParamDoc("The password of the user.") password: String
    ): AuthenticationResponse

    @RpcDoc("Refreshes an expired access token.", errors = ["IllegalArgumentException", "IllegalStateException"])
    suspend fun refreshToken(
        @RpcParamDoc("The refresh token.") refreshToken: String
    ): AuthenticationResponse

    @RpcDoc(
        "Creates a new session for another device (e.g. Apple TV) on behalf of the authenticated user.",
        errors = ["IllegalStateException"]
    )
    suspend fun createDeviceSession(
        @RpcParamDoc("The user agent of the device the session is created for.") userAgent: String
    ): AuthenticationResponse

    @RpcDoc("Get the ways to sign in that this server offers.")
    suspend fun getLoginOptions(): LoginOptions

    @RpcDoc(
        "Starts a sign-in through the OpenID Connect provider and returns the address to open in the browser of " +
            "the user. The browser comes back to the redirect address with the query parameters `code` and `state`, or " +
            "with `error`, `error_description` and `state`. The error is one of `access_denied`, `not_linked`, " +
            "`username_taken`, `username_missing`, `provider_error` or `server_error`. Before a successful sign-in returns " +
            "to the address of an app, the browser asks the user to confirm it.",
        errors = ["IllegalArgumentException", "IllegalStateException"]
    )
    suspend fun startOidcLogin(
        @RpcParamDoc("The redirect address and the values that bind the sign-in to this client.")
        request: OidcLoginRequest
    ): OidcLoginStart

    @RpcDoc(
        "Completes a sign-in through the OpenID Connect provider and returns JWT token. A code is valid for 60 seconds " +
            "and for one call, also when the call fails.",
        errors = ["IllegalArgumentException", "IllegalStateException"]
    )
    suspend fun finishOidcLogin(
        @RpcParamDoc("The code from the redirect address and the matching code verifier.")
        completion: OidcLoginCompletion
    ): AuthenticationResponse
}
