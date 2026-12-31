<script lang="ts">
	import { onMount } from "svelte";
	import type { Snippet } from "svelte";

	interface Props {
		radius?: number;
		border?: number;
		lightness?: number;
		displace?: number;
		blend?: string;
		xChannel?: "R" | "G" | "B";
		yChannel?: "R" | "G" | "B";
		alpha?: number;
		blur?: number;
		rOffset?: number;
		gOffset?: number;
		bOffset?: number;
		scale?: number;
		frost?: number;
		fallbackBlur?: number;
		fallbackSaturation?: number;
		class?: string;
		containerClass?: string;
		aberration?: number; // сдвиг R/B каналов в px (например 2–6)
		dim?: number;        // лёгкое затемнение 0..0.35
		children?: Snippet;
	}

	let {
		radius = 16,
		border: borderProp = 0.07,
		lightness = 50,
		displace,
		blend = "difference",
		xChannel = "R",
		yChannel = "B",
		alpha = 0.93,
		blur = 3,
		rOffset = -4,
		gOffset = 0,
		bOffset = 6,
		scale = -95,
		frost = 0.02,
		fallbackBlur = 20,
		fallbackSaturation = 180,
		class: className = "",
		containerClass = "",
		aberration = 20,
		dim = 0.08,
		children,
	}: Props = $props();

	let liquidGlassRoot: HTMLDivElement | undefined = $state();
	let dimensions = $state({ width: 248, height: 600 });
	let filterId = $state("");

	const safeW = $derived(Math.max(2, Math.round(dimensions.width)));
	const safeH = $derived(Math.max(2, Math.round(dimensions.height)));
	const clampedDim = $derived(Math.min(0.35, Math.max(0, dim)));
	
	const rScale = $derived(scale + rOffset - aberration);
	const gScale = $derived(scale + gOffset);
	const bScale = $derived(scale + bOffset + aberration);

	let displacementImage = $derived.by(() => {
		const brd = Math.min(safeW, safeH) * (borderProp * 0.5);
		const innerW = Math.max(1, safeW - brd * 2);
		const innerH = Math.max(1, safeH - brd * 2);

		return `<svg viewBox="0 0 ${safeW} ${safeH}" xmlns="http://www.w3.org/2000/svg"><defs><linearGradient id="red-${filterId}" x1="100%" y1="0%" x2="0%" y2="0%"><stop offset="0%" stop-color="#0000"/><stop offset="100%" stop-color="red"/></linearGradient><linearGradient id="blue-${filterId}" x1="0%" y1="0%" x2="0%" y2="100%"><stop offset="0%" stop-color="#0000"/><stop offset="100%" stop-color="blue"/></linearGradient></defs><rect x="0" y="0" width="${safeW}" height="${safeH}" fill="black"/><rect x="0" y="0" width="${safeW}" height="${safeH}" rx="${radius}" fill="url(#red-${filterId})"/><rect x="0" y="0" width="${safeW}" height="${safeH}" rx="${radius}" fill="url(#blue-${filterId})" style="mix-blend-mode:${blend}"/><rect x="${brd}" y="${brd}" width="${innerW}" height="${innerH}" rx="${radius}" fill="hsl(0 0% ${lightness}% / ${alpha})" style="filter:blur(${blur}px)"/></svg>`;
	});

	let displacementDataUri = $derived(
		`data:image/svg+xml,${encodeURIComponent(displacementImage)}`
	);

	let ready = $state(false);

	$effect(() => {
		const uri = displacementDataUri;
		if (!filterId) return;

		let cancelled = false;
		let frame = 0;
		const img = new Image();
		img.src = uri;

		img.decode()
			.catch(() => {})
			.then(() => {
				if (cancelled) return;
				// два кадра, чтобы фильтр успел попасть в отрисовку
				frame = requestAnimationFrame(() => {
					frame = requestAnimationFrame(() => (ready = true));
				});
			});

		return () => {
			cancelled = true;
			cancelAnimationFrame(frame);
			ready = false; // после ресайза фильтр подключится заново
		};
	});

	let backdropStyle = $derived(
		ready
			? `--frost:${frost};--lg-dim:${clampedDim};border-radius:${radius}px;backdrop-filter:url(#displacementFilter-${filterId});-webkit-backdrop-filter:url(#displacementFilter-${filterId});--lg-fallback-blur:${fallbackBlur}px;--lg-fallback-saturation:${fallbackSaturation}%;`
			: `--frost:${frost};--lg-dim:${clampedDim};border-radius:${radius}px;--lg-fallback-blur:${fallbackBlur}px;--lg-fallback-saturation:${fallbackSaturation}%;`
	);

	function cn(...inputs: (string | undefined | null | false)[]): string {
		return inputs.filter(Boolean).join(" ");
	}

	onMount(() => {
		filterId = `lg-${Math.random().toString(36).slice(2, 8)}`;

		if (!liquidGlassRoot) return;

		const observer = new ResizeObserver((entries) => {
			const entry = entries[0];
			if (!entry) return;

			let width = 0;
			let height = 0;

			if (entry.borderBoxSize && entry.borderBoxSize.length) {
				width = entry.borderBoxSize[0]!.inlineSize;
				height = entry.borderBoxSize[0]!.blockSize;
			} else if (entry.contentRect) {
				width = entry.contentRect.width;
				height = entry.contentRect.height;
			}

			if (width > 0 && height > 0) {
				dimensions = { width, height };
			}
		});

		observer.observe(liquidGlassRoot);

			const timer = setTimeout(() => {
			const el = liquidGlassRoot;
			if (!el) return;
			const v = el.style.backdropFilter;
			el.style.backdropFilter = "none";
			requestAnimationFrame(() =>
				requestAnimationFrame(() => (el.style.backdropFilter = v))
			);
		}, 700);



		return () =>{ observer.disconnect();clearTimeout(timer);}
	});
</script>

<div
	bind:this={liquidGlassRoot}
	class={cn("liquid-glass-effect", containerClass)}
	style={backdropStyle}
>
	{#if children}
		<div class={cn("liquid-glass-slot", className)}>
			{@render children()}
		</div>
	{/if}

	{#if filterId}
		<svg class="liquid-glass-filter" xmlns="http://www.w3.org/2000/svg" aria-hidden="true">
			<defs>
				<filter id="displacementFilter-{filterId}" color-interpolation-filters="sRGB">
					<feImage x="0" y="0" width="100%" height="100%" href={displacementDataUri} result="map" />
					<feDisplacementMap
						in="SourceGraphic"
						in2="map"
						xChannelSelector={xChannel}
						yChannelSelector={yChannel}
						scale={rScale}
						result="dispRed"
					/>
					<feColorMatrix
						in="dispRed"
						type="matrix"
						values="1 0 0 0 0  0 0 0 0 0  0 0 0 0 0  0 0 0 1 0"
						result="red"
					/>
					<feDisplacementMap
						in="SourceGraphic"
						in2="map"
						xChannelSelector={xChannel}
						yChannelSelector={yChannel}
						scale={gScale}
						result="dispGreen"
					/>
					<feColorMatrix
						in="dispGreen"
						type="matrix"
						values="0 0 0 0 0  0 1 0 0 0  0 0 0 0 0  0 0 0 1 0"
						result="green"
					/>
					<feDisplacementMap
						in="SourceGraphic"
						in2="map"
						xChannelSelector={xChannel}
						yChannelSelector={yChannel}
						scale={bScale}
						result="dispBlue"
					/>
					<feColorMatrix
						in="dispBlue"
						type="matrix"
						values="0 0 0 0 0  0 0 0 0 0  0 0 1 0 0  0 0 0 1 0"
						result="blue"
					/>
					<feBlend in="red" in2="green" mode="screen" result="rg" />
					<feBlend in="rg" in2="blue" mode="screen" result="output" />
					{#if displace !== undefined}
						<feGaussianBlur stdDeviation={displace} />
					{/if}
				</filter>
			</defs>
		</svg>
	{/if}
</div>

<style>
	.liquid-glass-effect {
		position: relative;
		display: block;
		opacity: 1;
		border-radius: inherit;
		background: light-dark(hsl(0 0% 100% / var(--frost, 0)), hsl(0 0% 0% / var(--frost, 0)));
		box-shadow:
			0 0 2px 1px
				light-dark(
					color-mix(in oklch, canvasText, #0000 85%),
					color-mix(in oklch, canvasText, #0000 90%)
				)
				inset,
			0 0 10px 4px
				light-dark(
					color-mix(in oklch, canvasText, #0000 90%),
					color-mix(in oklch, canvasText, #0000 95%)
				)
				inset,
			0px 4px 16px rgba(17, 17, 26, 0.05),
			0px 8px 24px rgba(17, 17, 26, 0.05),
			0px 16px 56px rgba(17, 17, 26, 0.05),
			0px 4px 16px rgba(17, 17, 26, 0.05) inset,
			0px 8px 24px rgba(17, 17, 26, 0.05) inset,
			0px 16px 56px rgba(17, 17, 26, 0.05) inset;
	}

	.liquid-glass-effect::before {
		content: "";
		position: absolute;
		inset: 0;
		border-radius: inherit;
		pointer-events: none;
		background:
			radial-gradient(
				circle at 50% 50%,
				transparent 55%,
				rgba(0, 0, 0, var(--lg-dim, 0.08)) 100%
			),
			linear-gradient(
				180deg,
				rgba(0, 0, 0, calc(var(--lg-dim, 0.08) * 0.55)),
				rgba(0, 0, 0, calc(var(--lg-dim, 0.08) * 1.15))
			);
	}

	.liquid-glass-slot {
		width: 100%;
		height: 100%;
		overflow: hidden;
		border-radius: inherit;
	}

	.liquid-glass-filter {
		position: absolute;
		inset: 0;
		width: 100%;
		height: 100%;
		pointer-events: none;
	}

	:root[data-material="liquid-glass"] .glass-setting-surface{
  background: color-mix(
    in srgb,
    var(--card-bg) calc(52% + var(--playle-material-intensity, 0.72) * 26%),
    transparent
  );
  backdrop-filter: blur(12px) saturate(130%);
  -webkit-backdrop-filter: blur(12px) saturate(130%);
  border: 1px solid rgba(255, 255, 255, 0.14);
  box-shadow:
    inset 0 1px 0 rgba(255, 255, 255, 0.14),
    inset 0 -1px 0 rgba(255, 255, 255, 0.04),
    0 8px 32px rgba(0, 0, 0, 0.22);
}
</style>