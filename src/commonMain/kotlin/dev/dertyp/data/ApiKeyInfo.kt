@file:UseContextualSerialization(PlatformUUID::class)

package dev.dertyp.data

import dev.dertyp.PlatformUUID
import dev.dertyp.rpc.annotations.FieldDoc
import dev.dertyp.rpc.annotations.ModelDoc
import kotlinx.serialization.Serializable
import kotlinx.serialization.UseContextualSerialization

@Serializable
@ModelDoc("Metadata about an API key. Never contains the secret itself.")
data class ApiKeyInfo(
    @FieldDoc("The API key unique identifier.")
    val id: PlatformUUID,
    @FieldDoc("Human-readable label describing where the key is used.")
    val label: String,
    @FieldDoc("Unix timestamp (ms) when the key was created.")
    val createdAt: Long,
    @FieldDoc("Unix timestamp (ms) of the last successful authentication with this key, if any.")
    val lastUsed: Long? = null,
    @FieldDoc("Unix timestamp (ms) at which the key expires, if ever.")
    val expiresAt: Long? = null,
    @FieldDoc("Whether the key has been revoked.")
    val isRevoked: Boolean = false,
    @FieldDoc("Identifiers of the scopes granted to this key.")
    val scopes: List<String> = emptyList(),
)

@Serializable
@ModelDoc("Describes an API key scope that can be granted to keys.")
data class ApiKeyScopeInfo(
    @FieldDoc("The unique scope identifier.")
    val id: String,
    @FieldDoc("Human-readable scope name.")
    val name: String,
    @FieldDoc("Description of what the scope grants access to.")
    val description: String,
    @FieldDoc("Origin of the scope: \"server\" for built-in scopes, otherwise the id of the plugin that registered it.")
    val source: String,
)

@Serializable
@ModelDoc("The API key grants of one REST service.")
data class ApiServicePermissions(
    @FieldDoc("Name of the REST service, the first segment of its route paths.")
    val service: String,
    @FieldDoc("Scope that grants every route of the service.")
    val serviceScope: String,
    @FieldDoc("Scope that grants the read routes (GET) of the service. Null when the service has no read routes.")
    val readScope: String? = null,
    @FieldDoc("The methods of the service that a key can be granted one by one.")
    val methods: List<ApiMethodPermission> = emptyList(),
)

@Serializable
@ModelDoc("The API key grant of one REST method.")
data class ApiMethodPermission(
    @FieldDoc("Scope that grants only this method.")
    val scope: String,
    @FieldDoc("Name of the service method.")
    val function: String,
    @FieldDoc("HTTP method of the route.")
    val httpMethod: String,
    @FieldDoc("Path of the route, with path parameters in braces.")
    val path: String,
    @FieldDoc("Whether only admins can call the method.")
    val requiresAdmin: Boolean = false,
    @FieldDoc("Capability a user needs to call the method, if any.")
    val requiredCapability: UserCapability? = null,
    @FieldDoc("Whether the current user can grant this method to a key. A key never gets more rights than its owner.")
    val grantable: Boolean,
)
