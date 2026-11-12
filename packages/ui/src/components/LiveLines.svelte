<script lang="ts" module>
	import type { Attachment } from 'svelte/attachments';
	import { FIELD, program } from '#ui/shader.js';

	const SCALE = 360;
	const LEVELS = 9;
	const INTERVAL = 1000 / 20;
	const FRAGMENT = `#extension GL_OES_standard_derivatives : enable
${FIELD}uniform vec2 o;
uniform float d;
uniform float t;
uniform float w;
uniform float g;
void main(){
  float f;
  vec3 col=field((o+gl_FragCoord.xy/d)/${SCALE}.,t,f);
  float v=f*${LEVELS}.;
  float k=d*w;
  float a=(1.-min(abs(fract(v-.5)-.5)/max(fwidth(v),1e-4)/max(k,1.),1.))*min(k,1.);
  gl_FragColor=vec4(mix(col,vec3(.5),g)*a,a);
}`;

	type Shared = {
		gl: WebGLRenderingContext;
		origin: WebGLUniformLocation | null;
		ratio: WebGLUniformLocation | null;
		time: WebGLUniformLocation | null;
		line: WebGLUniformLocation | null;
		gray: WebGLUniformLocation | null;
		still: boolean;
		resize: ResizeObserver;
		view: IntersectionObserver;
		page: ResizeObserver;
	};

	const shown: HTMLCanvasElement[] = [];
	const moving: HTMLCanvasElement[] = [];
	const clocks = new WeakMap<Element, [number, number]>();
	const looks = new WeakMap<Element, [number, number, number]>();
	let origins = new WeakMap<Element, [number, number]>();
	let shared: Shared | null = null;
	let broken = false;
	let frame = 0;
	let last = 0;

	const drop = (list: HTMLCanvasElement[], canvas: HTMLCanvasElement) => {
		const index = list.indexOf(canvas);
		if (index >= 0) list.splice(index, 1);
	};

	const elapsed = (canvas: Element, now: number) => {
		const [time, since] = clocks.get(canvas) ?? [0, 0];
		return since ? time + (now - since) / 1000 : time;
	};

	const draw = (s: Shared, canvas: HTMLCanvasElement) => {
		const ctx = canvas.getContext('2d');
		const ratio = Math.min(devicePixelRatio, 2);
		const width = Math.round(canvas.clientWidth * ratio);
		const height = Math.round(canvas.clientHeight * ratio);
		if (!ctx || !width || !height) return;
		const source = s.gl.canvas as HTMLCanvasElement;
		if (canvas.width !== width) canvas.width = width;
		if (canvas.height !== height) canvas.height = height;
		if (source.width < width) source.width = width;
		if (source.height < height) source.height = height;
		let origin = origins.get(canvas);
		if (!origin) {
			const rect = canvas.getBoundingClientRect();
			origin = [rect.left + scrollX, rect.top + scrollY];
			origins.set(canvas, origin);
		}
		const [left, top] = origin;
		const [line, speed, gray] = looks.get(canvas) ?? [1, 1, 0];
		s.gl.viewport(0, 0, width, height);
		s.gl.uniform2f(s.origin, left, -(top + height / ratio));
		s.gl.uniform1f(s.ratio, ratio);
		s.gl.uniform1f(s.line, line);
		s.gl.uniform1f(s.gray, gray);
		s.gl.uniform1f(s.time, 20 + elapsed(canvas, performance.now()) * speed);
		s.gl.drawArrays(s.gl.TRIANGLES, 0, 3);
		ctx.clearRect(0, 0, width, height);
		ctx.drawImage(source, 0, source.height - height, width, height, 0, 0, width, height);
	};

	const loop = (now: number) => {
		frame = 0;
		if (!shared || !moving.length) return;
		if (now - last >= INTERVAL) {
			last = now;
			for (const canvas of moving) if (shown.includes(canvas)) draw(shared, canvas);
		}
		frame = requestAnimationFrame(loop);
	};

	const init = (): Shared | null => {
		const gl = document.createElement('canvas').getContext('webgl', { antialias: false });
		const linked = gl?.getExtension('OES_standard_derivatives') && program(gl, FRAGMENT);
		if (!gl || !linked) {
			gl?.getExtension('WEBGL_lose_context')?.loseContext();
			broken = true;
			return null;
		}
		const s: Shared = {
			gl,
			origin: gl.getUniformLocation(linked, 'o'),
			ratio: gl.getUniformLocation(linked, 'd'),
			time: gl.getUniformLocation(linked, 't'),
			line: gl.getUniformLocation(linked, 'w'),
			gray: gl.getUniformLocation(linked, 'g'),
			still: matchMedia('(prefers-reduced-motion: reduce)').matches,
			resize: new ResizeObserver((entries) => {
				for (const entry of entries) {
					origins.delete(entry.target);
					draw(s, entry.target as HTMLCanvasElement);
				}
			}),
			view: new IntersectionObserver((entries) => {
				for (const entry of entries) {
					const canvas = entry.target as HTMLCanvasElement;
					drop(shown, canvas);
					if (!entry.isIntersecting) continue;
					origins.delete(canvas);
					shown.push(canvas);
					draw(s, canvas);
				}
			}),
			page: new ResizeObserver(() => {
				origins = new WeakMap();
				for (const canvas of shown) draw(s, canvas);
			})
		};
		s.page.observe(document.documentElement);
		return s;
	};

	const live =
		(line: number, speed: number, gray: boolean): Attachment<HTMLCanvasElement> =>
		(canvas) => {
			if (!shared && !broken) shared = init();
			const s = shared;
			if (!s || !canvas.getContext('2d')) return;
			looks.set(canvas, [line, speed, gray ? 1 : 0]);
			s.resize.observe(canvas);
			s.view.observe(canvas);
			const host = canvas.parentElement;
			const enter = () => {
				if (s.still) return;
				const now = performance.now();
				clocks.set(canvas, [elapsed(canvas, now), now]);
				if (!moving.includes(canvas)) moving.push(canvas);
				frame ||= requestAnimationFrame(loop);
			};
			const leave = () => {
				clocks.set(canvas, [elapsed(canvas, performance.now()), 0]);
				drop(moving, canvas);
			};
			host?.addEventListener('pointerenter', enter);
			host?.addEventListener('pointerleave', leave);

			return () => {
				host?.removeEventListener('pointerenter', enter);
				host?.removeEventListener('pointerleave', leave);
				drop(moving, canvas);
				drop(shown, canvas);
				origins.delete(canvas);
				s.resize.unobserve(canvas);
				s.view.unobserve(canvas);
			};
		};
</script>

<script lang="ts">
	import { cn } from '#ui/utils.js';

	let {
		class: className,
		line = 1,
		speed = 1,
		gray = false
	}: { class?: string; line?: number; speed?: number; gray?: boolean } = $props();
</script>

<canvas
	aria-hidden="true"
	class={cn(
		'pointer-events-none absolute inset-0 -z-10 size-full opacity-30 motion-safe:transition-opacity motion-safe:duration-300 [:hover>&]:opacity-35',
		className
	)}
	{@attach live(line, speed, gray)}
></canvas>
