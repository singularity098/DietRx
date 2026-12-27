package io.github.singularity098.dietrx

import java.io.IOException
import java.net.HttpURLConnection
import java.net.URL

/**
 * Open Food Facts (openfoodfacts.org): a free, open database of packaged
 * foods, looked up by barcode. Only the barcode is sent.
 */
object FoodFacts {
    private const val FIELDS = "product_name,product_name_en,generic_name,generic_name_en,brands,ingredients_text," +
        "ingredients_text_en,serving_quantity,serving_size,nutriments,allergens_tags,traces_tags,labels_tags,image_front_small_url"

    /** The product's JSON, or null when it isn't known. Throws when there's no answer to go by. */
    fun fetch(barcode: String): String? {
        val url = URL("https://world.openfoodfacts.org/api/v2/product/$barcode.json?fields=$FIELDS")
        val c = url.openConnection() as HttpURLConnection
        return try {
            c.connectTimeout = 10_000
            c.readTimeout = 15_000
            // Open Food Facts asks apps to name themselves.
            c.setRequestProperty("User-Agent", "DietRx/${BuildConfig.VERSION_NAME} (Android)")
            val code = c.responseCode
            when (code) {
                in 200..299 -> c.inputStream.bufferedReader().use { it.readText() }
                404 -> null
                // Down, or too many requests: that says nothing about the product.
                else -> throw IOException("Open Food Facts answered $code")
            }
        } finally {
            c.disconnect()
        }
    }
}
