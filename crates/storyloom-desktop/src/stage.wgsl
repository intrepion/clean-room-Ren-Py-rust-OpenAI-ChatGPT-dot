struct Output {
 @builtin(position) position: vec4<f32>,
 @location(0) uv: vec2<f32>,
 @location(1) color: vec4<f32>,
}
@group(0) @binding(0) var atlas: texture_2d<f32>;
@group(0) @binding(1) var atlas_sampler: sampler;
@vertex fn vs(@location(0) pos: vec2<f32>, @location(1) uv: vec2<f32>, @location(2) color: vec4<f32>) -> Output {
 var out: Output;
 out.position = vec4<f32>(pos,0.0,1.0);
 out.uv = uv;
 out.color = color;
 return out;
}
@fragment fn fs(in: Output) -> @location(0) vec4<f32> {
 let alpha = textureSample(atlas,atlas_sampler,in.uv).r;
 return vec4<f32>(in.color.rgb,in.color.a*alpha);
}

@fragment fn fs_image(in: Output) -> @location(0) vec4<f32> { return textureSample(atlas,atlas_sampler,in.uv) * in.color; }
