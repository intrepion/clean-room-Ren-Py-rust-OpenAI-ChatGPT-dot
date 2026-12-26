#if os(iOS)
import MetalKit
import SwiftUI
import QuartzCore

private struct StageVertex {
    var position: SIMD2<Float>
    var uv: SIMD2<Float>
    var color: SIMD4<Float>
}

/// Event-driven GPU stage. Native SwiftUI provides accessible text and controls.
struct MetalStage: UIViewRepresentable {
    let state: StoryState
    let assets: [String: Data]
    let engine:StoryEngine
    let rigGeneration:Int
    let animateRig:Bool

    func makeCoordinator() -> Renderer { Renderer() }
    func makeUIView(context: Context) -> MTKView {
        let view = MTKView(frame: .zero, device: MTLCreateSystemDefaultDevice())
        view.colorPixelFormat = .bgra8Unorm
        view.isPaused = true
        view.enableSetNeedsDisplay = true
        view.delegate = context.coordinator
        context.coordinator.setup(view)
        view.isAccessibilityElement = false
        return view
    }
    func updateUIView(_ view: MTKView, context: Context) {
        context.coordinator.update(state:state,assets:assets,engine:engine,generation:rigGeneration,animate:animateRig,view:view)
        view.setNeedsDisplay()
    }

    @MainActor final class Renderer: NSObject, @preconcurrency MTKViewDelegate {
        private var queue: MTLCommandQueue?
        private var pipeline: MTLRenderPipelineState?
        private var loader: MTKTextureLoader?
        private var white: MTLTexture?
        private var textures: [String: MTLTexture] = [:]
        private var data: [String: Data] = [:]
        private var state: StoryState?
        private var engine:StoryEngine?
        private var rigGeneration:Int?
        private var rigStart:CFTimeInterval?

        func setup(_ view: MTKView) {
            guard let device = view.device else { return }
            queue = device.makeCommandQueue()
            loader = MTKTextureLoader(device: device)
            let source = """
            #include <metal_stdlib>
            using namespace metal;
            struct V { float2 position; float2 uv; float4 color; };
            struct Out { float4 position [[position]]; float2 uv; float4 color; };
            vertex Out stage_v(const device V *v [[buffer(0)]], uint i [[vertex_id]]) {
                return {float4(v[i].position,0,1), v[i].uv, v[i].color};
            }
            fragment float4 stage_f(Out in [[stage_in]], texture2d<float> image [[texture(0)]]) {
                constexpr sampler s(filter::linear, address::clamp_to_edge);
                return image.sample(s,in.uv)*in.color;
            }
            """
            do {
                let library = try device.makeLibrary(source: source, options: nil)
                let descriptor = MTLRenderPipelineDescriptor()
                descriptor.vertexFunction = library.makeFunction(name: "stage_v")
                descriptor.fragmentFunction = library.makeFunction(name: "stage_f")
                let attachment = descriptor.colorAttachments[0]!
                attachment.pixelFormat = view.colorPixelFormat
                attachment.isBlendingEnabled = true
                attachment.sourceRGBBlendFactor = .sourceAlpha
                attachment.destinationRGBBlendFactor = .oneMinusSourceAlpha
                attachment.sourceAlphaBlendFactor = .one
                attachment.destinationAlphaBlendFactor = .oneMinusSourceAlpha
                pipeline = try device.makeRenderPipelineState(descriptor: descriptor)
                let desc = MTLTextureDescriptor.texture2DDescriptor(pixelFormat: .rgba8Unorm, width: 1, height: 1, mipmapped: false)
                white = device.makeTexture(descriptor: desc)
                let pixel: [UInt8] = [255, 255, 255, 255]
                pixel.withUnsafeBytes { bytes in
                    white?.replace(region: MTLRegionMake2D(0, 0, 1, 1), mipmapLevel: 0, withBytes: bytes.baseAddress!, bytesPerRow: 4)
                }
            } catch { NSLog("Storyloom Metal setup: %@", String(describing: error)) }
        }
        func update(state: StoryState, assets: [String: Data],engine:StoryEngine,generation:Int,animate:Bool,view:MTKView) {
            self.engine=engine
            if rigGeneration != generation {
                rigGeneration=generation
                rigStart=animate && state.rigFrame.duration>0 ? CACurrentMediaTime():nil
                view.isPaused=rigStart==nil
                view.enableSetNeedsDisplay=rigStart==nil
            }
            if data != assets { textures.removeAll(); data = assets }
            self.state = state
            // Only currently visible compressed images become GPU textures.
            let keys = Set(["background|\(state.background)|"] + state.sprites.map { "sprite|\($0.character)|\($0.pose)" } + state.rigFrame.meshes.map(\.assetKey))
            textures = textures.filter { keys.contains($0.key) }
            for key in keys where textures[key] == nil {
                if let bytes = assets[key], let texture = try? loader?.newTexture(data: bytes, options: [.SRGB: false]) {
                    textures[key] = texture
                }
            }
        }
        func mtkView(_ view: MTKView, drawableSizeWillChange size: CGSize) { view.setNeedsDisplay() }
        func draw(in view: MTKView) {
            guard let state, let pipeline, let white, let command = queue?.makeCommandBuffer(),
                  let pass = view.currentRenderPassDescriptor, let drawable = view.currentDrawable,
                  let encoder = command.makeRenderCommandEncoder(descriptor: pass) else { return }
            encoder.setRenderPipelineState(pipeline)
            func rect(_ x: Float, _ y: Float, _ w: Float, _ h: Float, _ color: SIMD4<Float>, _ image: MTLTexture? = nil) {
                func vertex(_ a: Float, _ b: Float, _ u: Float, _ v: Float) -> StageVertex {
                    StageVertex(position: SIMD2(a * 2 - 1, 1 - b * 2), uv: SIMD2(u,v), color: color)
                }
                let a = vertex(x,y,0,0), b = vertex(x+w,y,1,0), c = vertex(x+w,y+h,1,1), d = vertex(x,y+h,0,1)
                let vertices = [a,b,c,a,c,d]
                vertices.withUnsafeBytes { encoder.setVertexBytes($0.baseAddress!, length: $0.count, index: 0) }
                encoder.setFragmentTexture(image ?? white, index: 0)
                encoder.drawPrimitives(type: .triangle, vertexStart: 0, vertexCount: 6)
            }
            let opaque = SIMD4<Float>(1,1,1,1)
            if let bg = textures["background|\(state.background)|"] {
                rect(0,0,1,1,opaque,bg)
            } else {
                let morning = state.background == "morning"
                rect(0,0,1,1,morning ? SIMD4(0.78,0.53,0.38,1) : SIMD4(0.19,0.33,0.41,1))
                rect(0,0.58,1,0.42,SIMD4(0.17,0.27,0.32,1))
                rect(0.76,0.12,0.12,0.53,SIMD4(0.22,0.22,0.26,1))
                rect(0.77,0.13,0.10,0.06,SIMD4(0.97,0.76,0.34,1))
            }
            for sprite in state.sprites {
                let center: Float = sprite.slot == "left" ? 0.22 : sprite.slot == "right" ? 0.78 : 0.5
                let t=sprite.transform, scale=Float(t.scale)/100
                func spriteRect(_ x: Float,_ y: Float,_ w: Float,_ h: Float,_ color: SIMD4<Float>,_ image: MTLTexture? = nil) {
                    var adjusted=color;adjusted.w *= Float(t.opacity)/100
                    rect(center+(x-center)*scale+Float(t.x)/100, 1+(y-1)*scale+Float(t.y)/100, w*scale,h*scale,adjusted,image)
                }
                if let art = textures["sprite|\(sprite.character)|\(sprite.pose)"] {
                    let height: Float = 0.9
                    let aspect = Float(art.width) / Float(art.height)
                    let viewAspect = Float(view.drawableSize.width / max(1, view.drawableSize.height))
                    let width = min(0.48, height * aspect / max(0.1,viewAspect))
                    spriteRect(center-width/2,1-height,width,height,opaque,art)
                } else {
                    spriteRect(center-0.10,0.31,0.20,0.28,SIMD4(0.76,0.48,0.34,1))
                    spriteRect(center-0.12,0.57,0.24,0.43,SIMD4(0.30,0.45,0.48,1))
                    spriteRect(center-0.11,0.26,0.22,0.11,SIMD4(0.18,0.14,0.14,1))
                    spriteRect(center-0.05,0.43,0.025,0.018,SIMD4(0.12,0.10,0.10,1))
                    spriteRect(center+0.025,0.43,0.025,0.018,SIMD4(0.12,0.10,0.10,1))
                }
            }
            var frame=state.rigFrame
            if let start=rigStart {
                let elapsed=max(0,(CACurrentMediaTime()-start)*1000)
                if elapsed>=Double(frame.duration){
                    rigStart=nil;view.isPaused=true;view.enableSetNeedsDisplay=true
                }else if let sample=try? engine?.rigFrame(UInt32(elapsed)){frame=sample}
            }
            for mesh in frame.meshes {
                let image=textures[mesh.assetKey]
                let cols=mesh.cols,rows=mesh.rows,alpha=Float(mesh.opacity)/1000
                let color:SIMD4<Float>=image != nil ? SIMD4(1,1,1,alpha) : (mesh.layer=="face" ? SIMD4(0.9,0.72,0.45,alpha):SIMD4(0.44,0.60,0.62,alpha))
                var vertices:[StageVertex]=[]
                vertices.reserveCapacity(cols*rows*6)
                for y in 0..<rows {for x in 0..<cols{
                    let i=y*(cols+1)+x,j=i+cols+1
                    for index in [i,i+1,j+1,i,j+1,j]{
                        let p=mesh.points[index]
                        vertices.append(StageVertex(position:SIMD2(Float(p.x)/500-1,1-Float(p.y)/500),uv:SIMD2(Float(index%(cols+1))/Float(cols),Float(index/(cols+1))/Float(rows)),color:color))
                    }
                }}
                vertices.withUnsafeBytes{encoder.setVertexBytes($0.baseAddress!,length:$0.count,index:0)}
                encoder.setFragmentTexture(image ?? white,index:0)
                encoder.drawPrimitives(type:.triangle,vertexStart:0,vertexCount:vertices.count)
            }
            encoder.endEncoding()
            command.present(drawable)
            if ProcessInfo.processInfo.arguments.contains("--storyloom-ci-smoke") {
                let receipt = URL.documentsDirectory.appendingPathComponent("metal-smoke.txt")
                command.addCompletedHandler { buffer in
                    if buffer.status == .completed {
                        try? Data("metal-frame-completed".utf8).write(to: receipt, options: .atomic)
                    }
                }
            }
            command.commit()
        }
    }
}
#endif
