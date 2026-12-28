package dev.dertyp.rpc.rest

import org.junit.jupiter.api.Test
import kotlin.test.assertEquals
import kotlin.test.assertNotNull
import kotlin.test.assertNull
import kotlin.test.assertTrue

class ParamBindingTest {

    private fun listSource(method: String, restBody: Boolean): ParamSource = ParamBinding.source(
        isPath = false,
        method = method,
        primitive = true,
        queryCollection = true,
        isSet = false,
        restBody = restBody
    )

    @Test
    fun `a list of primitives without RestBody stays a repeated query value`() {
        assertEquals(ParamSource.QUERY_LIST, listSource("POST", restBody = false))
        assertEquals(ParamSource.QUERY_LIST, listSource("GET", restBody = false))
    }

    @Test
    fun `a list of primitives with RestBody is bound from the body on every body verb`() {
        listOf("POST", "PUT", "DELETE").forEach { method ->
            assertNull(ParamBinding.restBodyError(method, isPath = false))
            assertEquals(ParamSource.BODY, listSource(method, restBody = true))
        }
    }

    @Test
    fun `a primitive and a set with RestBody are bound from the body`() {
        assertEquals(
            ParamSource.BODY,
            ParamBinding.source(
                isPath = false,
                method = "PUT",
                primitive = true,
                queryCollection = false,
                isSet = false,
                restBody = true
            )
        )
        assertEquals(
            ParamSource.BODY,
            ParamBinding.source(
                isPath = false,
                method = "POST",
                primitive = true,
                queryCollection = true,
                isSet = true,
                restBody = true
            )
        )
    }

    @Test
    fun `RestBody on a GET route is an error`() {
        val error = assertNotNull(ParamBinding.restBodyError("GET", isPath = false))
        assertTrue(error.contains("GET"))
    }

    @Test
    fun `RestBody on a path parameter is an error`() {
        val error = assertNotNull(ParamBinding.restBodyError("POST", isPath = true))
        assertTrue(error.contains("path parameter"))
    }
}
