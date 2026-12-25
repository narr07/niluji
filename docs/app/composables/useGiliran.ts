// Pergantian otomatis untuk gambar beranimasi: jalan hanya saat terlihat di layar, berhenti saat
// disorot/difokus, dan mati sejak awal kalau pengunjung memilih gerak minimal.
export function useGiliran(jumlah: () => number, jeda = 3500) {
	const wadah = ref<HTMLElement | null>(null);
	const aktif = ref(0);
	const jalan = ref(false);
	const tampak = ref(false);
	const ditahan = ref(false);
	let pengamat: IntersectionObserver | undefined;
	let waktu: ReturnType<typeof setInterval> | undefined;

	onMounted(() => {
		jalan.value = !window.matchMedia("(prefers-reduced-motion: reduce)").matches;
		pengamat = new IntersectionObserver(([e]) => (tampak.value = !!e?.isIntersecting), { threshold: 0.25 });
		if (wadah.value)
			pengamat.observe(wadah.value);
		waktu = setInterval(() => {
			if (jalan.value && tampak.value && !ditahan.value)
				aktif.value = (aktif.value + 1) % Math.max(1, jumlah());
		}, jeda);
	});
	onBeforeUnmount(() => {
		pengamat?.disconnect();
		clearInterval(waktu);
	});

	return { wadah, aktif, jalan, tampak, ditahan };
}
