<script setup lang="ts">
	import { joinURL, withTrailingSlash } from "ufo";

	const { data: page } = await useAsyncData("index", () => queryCollection("landing").path("/").first());
	if (!page.value) {
		throw createError({ statusCode: 404, statusMessage: "Halaman beranda tidak ditemukan", fatal: true });
	}

	const title = page.value.seo?.title || page.value.title;
	const description = page.value.seo?.description || page.value.description;

	useSeoMeta({
		titleTemplate: "",
		title,
		ogTitle: title,
		description,
		ogDescription: description,
		twitterTitle: title,
		twitterDescription: description
	});

	// Data terstruktur aplikasi untuk mesin pencari. Tanpa rating karena memang belum ada datanya.
	const { version } = useAppConfig();
	const runtimeConfig = useRuntimeConfig();
	const site = withTrailingSlash(joinURL(runtimeConfig.public.siteUrl as string, runtimeConfig.app.baseURL || "/"));
	useHead({
		script: [{
			type: "application/ld+json",
			innerHTML: JSON.stringify({
				"@context": "https://schema.org",
				"@type": "SoftwareApplication",
				"name": "NILUJI",
				"description": description,
				"url": site,
				"image": joinURL(site, "og-image.png"),
				"applicationCategory": "EducationalApplication",
				"operatingSystem": "Windows, macOS, Linux, Android",
				"softwareVersion": version,
				"downloadUrl": joinURL(site, "rilis/"),
				"inLanguage": "id-ID",
				"isAccessibleForFree": true,
				"license": "https://opensource.org/licenses/MIT",
				"offers": { "@type": "Offer", "price": "0", "priceCurrency": "IDR" },
				"author": { "@type": "Person", "name": "Dinar Permadi Yusup", "url": "https://permadi.dev" }
			})
		}]
	});
</script>

<template>
	<ContentRenderer
		v-if="page"
		:value="page"
		:prose="false"
		:components="{ a: 'prose-a' }"
	/>
</template>
