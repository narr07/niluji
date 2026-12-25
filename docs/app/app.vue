<script setup lang="ts">
	import { joinURL, withTrailingSlash } from "ufo";

	const { seo } = useAppConfig();
	const runtimeConfig = useRuntimeConfig();
	const baseURL = runtimeConfig.app.baseURL || "/";
	const siteUrl = runtimeConfig.public.siteUrl as string;
	const route = useRoute();

	// Halaman di-prerender sebagai folder/index.html, dan GitHub Pages mengalihkan /halaman ke
	// /halaman/. URL kanonis memakai alamat akhir itu supaya satu halaman tidak terhitung dua alamat.
	const canonical = computed(() => withTrailingSlash(joinURL(siteUrl, baseURL, route.path)));
	const ogImage = joinURL(siteUrl, baseURL, "og-image.png");

	const { data: navigation } = await useAsyncData("navigation", () => queryCollectionNavigation("docs"));
	const { data: files } = useLazyAsyncData("search", () => queryCollectionSearchSections("docs"), {
		server: false
	});

	useHead({
		meta: [
			{ name: "viewport", content: "width=device-width, initial-scale=1" },
			{ name: "theme-color", content: "#10b981" }
		],
		link: [
			{ rel: "icon", type: "image/svg+xml", href: `${baseURL}favicon.svg`.replace("//", "/") },
			{ rel: "icon", type: "image/x-icon", href: `${baseURL}favicon.ico`.replace("//", "/"), sizes: "48x48" },
			{ rel: "apple-touch-icon", href: `${baseURL}apple-touch-icon.png`.replace("//", "/") },
			{ rel: "canonical", href: canonical }
		],
		htmlAttrs: {
			lang: "id"
		},
		script: [{
			type: "application/ld+json",
			innerHTML: JSON.stringify({
				"@context": "https://schema.org",
				"@type": "WebSite",
				"name": seo?.siteName || "Dokumentasi NILUJI",
				"alternateName": "NILUJI",
				"url": withTrailingSlash(joinURL(siteUrl, baseURL)),
				"inLanguage": "id-ID",
				"publisher": { "@type": "Person", "name": "Dinar Permadi Yusup", "url": "https://permadi.dev" }
			})
		}]
	});

	useSeoMeta({
		titleTemplate: title => title ? `${title} - ${seo?.siteName}` : String(seo?.siteName || "Dokumentasi NILUJI"),
		ogSiteName: seo?.siteName,
		ogType: "website",
		ogLocale: "id_ID",
		ogUrl: canonical,
		ogImage,
		ogImageWidth: 1200,
		ogImageHeight: 630,
		ogImageAlt: "NILUJI, aplikasi ujian CBT offline untuk sekolah",
		twitterCard: "summary_large_image",
		twitterImage: ogImage,
		robots: "index, follow, max-image-preview:large"
	});

	provide("navigation", navigation);
</script>

<template>
	<UApp>
		<NuxtLoadingIndicator />

		<AppHeader />

		<UMain>
			<NuxtLayout>
				<NuxtPage />
			</NuxtLayout>
		</UMain>

		<AppFooter />

		<ClientOnly>
			<LazyUContentSearch
				:files="files"
				:navigation="navigation"
			/>
		</ClientOnly>
	</UApp>
</template>
