set_sched_ahead_time! 2

tracer = Module.new do
  %i[play synth sample play_chord control].each do |name|
    define_method(name) do |*args, &block|
      at = caller_locations.find { |l| l.path == "song" }
      if at
        beat = __system_thread_locals.get(:sonic_pi_spider_time).to_f
        File.open("/tmp/trace", "a") { |f| f.puts "#{beat} #{at.lineno}" }
      end
      super(*args, &block)
    end
  end
end
singleton_class.prepend(tracer)
