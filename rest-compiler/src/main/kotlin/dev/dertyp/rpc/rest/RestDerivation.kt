package dev.dertyp.rpc.rest

import com.google.devtools.ksp.getDeclaredFunctions
import com.google.devtools.ksp.processing.KSPLogger
import com.google.devtools.ksp.symbol.KSAnnotation
import com.google.devtools.ksp.symbol.KSAnnotated
import com.google.devtools.ksp.symbol.KSClassDeclaration
import com.google.devtools.ksp.symbol.KSFunctionDeclaration
import com.google.devtools.ksp.symbol.KSValueParameter
import com.google.devtools.ksp.symbol.Modifier
import com.squareup.kotlinpoet.CodeBlock
import com.squareup.kotlinpoet.UNIT
import com.squareup.kotlinpoet.ksp.toClassName
import com.squareup.kotlinpoet.ksp.toTypeName

private const val ANNOTATIONS = "dev.dertyp.rpc.annotations"
private const val REST_GET = "$ANNOTATIONS.RestGet"
private const val REST_POST = "$ANNOTATIONS.RestPost"
private const val REST_PUT = "$ANNOTATIONS.RestPut"
private const val REST_DELETE = "$ANNOTATIONS.RestDelete"
private const val REST_PATH = "$ANNOTATIONS.RestPath"
private const val REST_BODY = "$ANNOTATIONS.RestBody"
private const val REST_EXCLUDE = "$ANNOTATIONS.RestExclude"
private const val REST_PUBLIC = "$ANNOTATIONS.RestPublic"
private const val REST_FILE_RESPONSE = "$ANNOTATIONS.RestFileResponse"
private const val REST_NO_CONTENT_ON_NULL = "$ANNOTATIONS.RestNoContentOnNull"
private const val RPC_DOC = "$ANNOTATIONS.RpcDoc"
private const val RPC_PARAM_DOC = "$ANNOTATIONS.RpcParamDoc"

private const val DEPRECATED = "kotlin.Deprecated"

private val IGNORED_FUNCTIONS = setOf("<init>", "equals", "hashCode", "toString")

class RestDerivation(
    private val types: TypeClassifier,
    private val logger: KSPLogger
) {

    fun derive(declaration: KSClassDeclaration): RestService {
        val simpleName = declaration.simpleName.asString()
        val prefix = simpleName.removePrefix("I").removeSuffix("Service").replaceFirstChar { it.lowercase() }

        val declared = declaration.getDeclaredFunctions().toList()
        val routes = declared
            .filter { it.simpleName.asString() !in IGNORED_FUNCTIONS }
            .filter { isRestFunction(it) }
            .map { deriveRoute(declaration, it) }

        routes.groupBy { it.method to it.localPath }.filterValues { it.size > 1 }.forEach { (key, duplicates) ->
            logger.error(
                "[rest-compiler] $simpleName: duplicate route ${key.first} /$prefix/${key.second} from " +
                    duplicates.joinToString { it.functionName }
            )
        }

        val probeFunctions = declaration.getAllFunctions()
            .filter { it.isAbstract && it.simpleName.asString() !in IGNORED_FUNCTIONS }
            .map { function ->
                ProbeFunction(
                    name = function.simpleName.asString(),
                    isSuspend = function.modifiers.contains(Modifier.SUSPEND),
                    parameters = function.parameters.map { parameterName(it) to it.type.toTypeName() },
                    returnType = function.returnType?.toTypeName() ?: UNIT,
                    deprecationMessage = function.annotation(DEPRECATED)?.argument("message") as? String
                )
            }
            .toList()

        declaration.getAllProperties().forEach {
            logger.warn("[rest-compiler] $simpleName declares property ${it.simpleName.asString()}; not supported")
        }

        return RestService(
            declaration = declaration,
            className = declaration.toClassName(),
            simpleName = simpleName,
            qualifiedName = declaration.qualifiedName?.asString() ?: simpleName,
            prefix = prefix,
            routes = routes,
            probeFunctions = probeFunctions
        )
    }

    private fun isRestFunction(function: KSFunctionDeclaration): Boolean {
        if (function.hasAnnotation(REST_EXCLUDE)) return false
        if (function.modifiers.contains(Modifier.SUSPEND)) return true
        val returnType = function.returnType?.resolve() ?: return false
        return types.isFlow(returnType)
    }

    private fun deriveRoute(owner: KSClassDeclaration, function: KSFunctionDeclaration): RestRoute {
        val ownerName = owner.simpleName.asString()
        val functionName = function.simpleName.asString()
        if (function.typeParameters.isNotEmpty()) {
            logger.error("[rest-compiler] $ownerName.$functionName is generic; generic functions are not supported")
        }

        val (method, rawName) = methodAndName(function)
        val explicitSegment = function.annotation(REST_PATH)?.argument("segment") as? String
        val localName = explicitSegment ?: rawName.replaceFirstChar { it.lowercase() }

        val parameters = function.parameters
        val typeParameter = parameters.firstOrNull {
            parameterName(it) == "type" && types.isPrimitive(it.type.resolve()) && isPathCandidate(it)
        }
        val idParameter = parameters.firstOrNull {
            val name = parameterName(it)
            name != "type" && (name == "id" || name.endsWith("Id")) &&
                types.isPrimitive(it.type.resolve()) && isPathCandidate(it)
        }

        var path = localName
        if (typeParameter != null) path = "{type}/$path"
        if (idParameter != null) path = "$path/{${parameterName(idParameter)}}"

        val restParams = parameters.mapIndexed { index, parameter ->
            deriveParam(ownerName, functionName, index, parameter, method, typeParameter, idParameter)
        }

        val returnType = function.returnType?.resolve()
        val isUnit = returnType == null || types.isUnit(returnType)
        val isFlow = returnType != null && types.isFlow(returnType)
        val flowItem = if (isFlow) types.firstArgument(returnType) else null
        val itemIsByteArray = flowItem != null && types.isByteArray(flowItem)

        val responseKind = when {
            isFlow && itemIsByteArray -> ResponseKind.BYTE_FLOW
            isFlow -> ResponseKind.SSE
            returnType != null && types.isByteArray(returnType) -> ResponseKind.BYTES
            isUnit -> ResponseKind.UNIT
            else -> ResponseKind.JSON
        }

        val jsonTransform = if (responseKind == ResponseKind.JSON && returnType != null) {
            types.responseTransform(returnType.makeNotNullable(), CodeBlock.of("result"), 0)
        } else {
            null
        }
        val sseTransform = if (responseKind == ResponseKind.SSE && returnType != null) {
            types.responseTransform(returnType.makeNotNullable(), CodeBlock.of("result"), 0)
        } else {
            null
        }

        val clientSource = when (responseKind) {
            ResponseKind.JSON -> returnType?.makeNotNullable()
            ResponseKind.SSE -> flowItem?.makeNotNullable()
            else -> null
        }
        val clientReceiver = CodeBlock.of(if (responseKind == ResponseKind.SSE) "item" else "result")
        val clientTransform = clientSource?.let { types.clientTransform(it, clientReceiver, 0) }
        val clientWireType = clientSource?.let {
            if (clientTransform != null) types.wireType(it) else types.declaredTypeName(it)
        }

        val doc = function.annotation(RPC_DOC)
        val summary = doc?.let { it.argument("description") as? String }
        val errors = doc?.let { annotation ->
            @Suppress("UNCHECKED_CAST")
            (annotation.argument("errors") as? List<Any?>)?.mapNotNull { it as? String }
        } ?: emptyList()

        val noContentOnNull = function.hasAnnotation(REST_NO_CONTENT_ON_NULL)
        if (noContentOnNull && (responseKind != ResponseKind.JSON || returnType?.isMarkedNullable != true)) {
            logger.error("[rest-compiler] $ownerName.$functionName has @RestNoContentOnNull but no nullable JSON return type")
        }

        val needsProbe = restParams.any { it.source != ParamSource.PATH && !it.nullable && it.hasDefault }

        return RestRoute(
            function = function,
            functionName = functionName,
            method = method,
            localPath = path,
            params = restParams,
            responseKind = responseKind,
            declaredReturnType = returnType?.toTypeName() ?: UNIT,
            safeReturnType = returnType?.let { types.safeType(it) } ?: UNIT,
            safeItemType = flowItem?.let { types.safeType(it) },
            sseItemType = flowItem?.let { types.declaredTypeName(it.makeNotNullable()) },
            sseTransform = sseTransform,
            jsonTransform = jsonTransform,
            itemIsByteArray = itemIsByteArray,
            isPublic = function.hasAnnotation(REST_PUBLIC),
            isFileResponse = function.hasAnnotation(REST_FILE_RESPONSE),
            isUnit = isUnit,
            summary = summary,
            errors = errors,
            needsProbe = needsProbe,
            multiBody = restParams.count { it.source == ParamSource.BODY } > 1,
            returnsNullable = returnType?.isMarkedNullable == true,
            noContentOnNull = noContentOnNull,
            clientWireType = clientWireType,
            clientTransform = clientTransform
        )
    }

    private fun deriveParam(
        ownerName: String,
        functionName: String,
        index: Int,
        parameter: KSValueParameter,
        method: String,
        typeParameter: KSValueParameter?,
        idParameter: KSValueParameter?
    ): RestParam {
        val name = parameterName(parameter)
        val type = parameter.type.resolve()
        if (types.isFunctionType(type)) {
            logger.error("[rest-compiler] $ownerName.$functionName parameter $name has a function type")
        }

        val isPath = parameter == typeParameter || parameter == idParameter
        val primitive = types.isPrimitive(type)
        val restBodyError = if (parameter.hasAnnotation(REST_BODY)) ParamBinding.restBodyError(method, isPath) else null
        restBodyError?.let { logger.error("[rest-compiler] $ownerName.$functionName parameter $name: $it", parameter) }
        val source = ParamBinding.source(
            isPath = isPath,
            method = method,
            primitive = primitive,
            queryCollection = types.isQueryCollection(type),
            isSet = types.isSet(type),
            restBody = parameter.hasAnnotation(REST_BODY) && restBodyError == null
        )

        if (isPath && !primitive) {
            logger.error("[rest-compiler] $ownerName.$functionName path parameter $name is not primitive")
        }

        val elementConverter = when (source) {
            ParamSource.PATH, ParamSource.QUERY -> types.converterFor(type)
            ParamSource.QUERY_LIST, ParamSource.QUERY_SET ->
                types.firstArgument(type)?.let { types.converterFor(it) } ?: types.converterFor(type)

            else -> null
        }

        val elementEncoder = when (source) {
            ParamSource.PATH, ParamSource.QUERY -> types.encoderFor(type)
            ParamSource.QUERY_LIST, ParamSource.QUERY_SET ->
                types.firstArgument(type)?.let { types.encoderFor(it) } ?: types.encoderFor(type)

            else -> null
        }

        return RestParam(
            index = index,
            name = name,
            declaredType = parameter.type.toTypeName(),
            elementConverter = elementConverter,
            safeType = types.safeType(type),
            nullable = type.isMarkedNullable,
            hasDefault = parameter.hasDefault,
            source = source,
            description = parameter.annotation(RPC_PARAM_DOC)?.argument("description") as? String,
            elementEncoder = elementEncoder
        )
    }

    private fun methodAndName(function: KSFunctionDeclaration): Pair<String, String> {
        val explicitMethod = when {
            function.hasAnnotation(REST_GET) -> "GET"
            function.hasAnnotation(REST_POST) -> "POST"
            function.hasAnnotation(REST_PUT) -> "PUT"
            function.hasAnnotation(REST_DELETE) -> "DELETE"
            else -> null
        }
        val (derivedMethod, derivedName) = methodAndNameFromPrefix(function.simpleName.asString())
        return (explicitMethod ?: derivedMethod) to derivedName
    }

    private fun methodAndNameFromPrefix(name: String): Pair<String, String> {
        val rule = RestRules.nameRules.firstOrNull {
            when (it.match) {
                RuleMatch.PREFIX_WORD -> name.startsWithWord(it.token)
                RuleMatch.INFIX -> name.contains(it.token)
            }
        } ?: return RestRules.DEFAULT_METHOD to name
        return rule.method to if (rule.stripPrefix) name.removePrefix(rule.token) else name
    }

    private fun isPathCandidate(parameter: KSValueParameter): Boolean =
        !parameter.hasDefault && !parameter.type.resolve().isMarkedNullable

    private fun String.startsWithWord(prefix: String): Boolean {
        if (!startsWith(prefix)) return false
        if (length == prefix.length) return true
        val next = this[prefix.length]
        return next.isUpperCase() || next.isDigit()
    }

    private fun parameterName(parameter: KSValueParameter): String = parameter.name?.asString() ?: "arg"
}

internal object ParamBinding {

    fun source(
        isPath: Boolean,
        method: String,
        primitive: Boolean,
        queryCollection: Boolean,
        isSet: Boolean,
        restBody: Boolean
    ): ParamSource = when {
        isPath -> ParamSource.PATH
        restBody -> ParamSource.BODY
        method != "GET" && !primitive -> ParamSource.BODY
        queryCollection && primitive -> if (isSet) ParamSource.QUERY_SET else ParamSource.QUERY_LIST
        primitive -> ParamSource.QUERY
        else -> ParamSource.QUERY_JSON
    }

    fun restBodyError(method: String, isPath: Boolean): String? = when {
        isPath -> "@RestBody on a path parameter; a parameter bound as a path segment cannot come from the request body"
        method == "GET" -> "@RestBody on a GET route; a request body is only bound on POST, PUT and DELETE routes"
        else -> null
    }
}

internal fun KSAnnotated.annotation(qualifiedName: String): KSAnnotation? = annotations.firstOrNull {
    it.annotationType.resolve().declaration.qualifiedName?.asString() == qualifiedName
}

internal fun KSAnnotated.hasAnnotation(qualifiedName: String): Boolean = annotation(qualifiedName) != null

internal fun KSAnnotation.argument(name: String): Any? =
    arguments.firstOrNull { it.name?.asString() == name }?.value
