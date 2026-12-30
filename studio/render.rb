require "cgi"
require "json"
require "fileutils"
SERVER = "/usr/lib/sonic-pi/app/server/ruby"
require "#{SERVER}/core.rb"
require "#{SERVER}/lib/sonicpi/osc/osc"

FADE = 4
LEAD_IN = 1.0
RATE = 44_100
MAX_LENGTH = 600
GLITCHED = 75

song_path, out_dir = ARGV
abort "usage: render <song.rb> <out-dir>" unless song_path && out_dir
source = File.read(song_path, encoding: "utf-8")
meta = source.lines.take_while { |l| l.start_with?("#") }
             .filter_map { |l| l.match(/^#\s*(\w+):\s*(.+)$/)&.captures }.to_h
missing = %w[title artist style length] - meta.keys
abort "#{song_path}: missing header: #{missing.join(", ")}" unless missing.empty?
length = meta["length"].to_f
abort "#{song_path}: length must be 1..#{MAX_LENGTH} seconds" unless length.between?(1, MAX_LENGTH)
slug = File.basename(song_path, ".rb")

events = Queue.new
gui = SonicPi::OSC::UDPServer.new(4558)
gui.add_global_method { |address, args| events << [address, args] }

jack = spawn("jackd", "-r", "-d", "dummy", "-r", RATE.to_s, "-p", "4096", %i[out err] => "/tmp/jack.log")
sleep 1
server = spawn("ruby", "#{SERVER}/bin/sonic-pi-server.rb", "-u", %i[out err] => "/tmp/server.log")
at_exit { [server, jack].each { |pid| Process.kill("KILL", pid) rescue nil } }

def wait_for(seconds)
  limit = Process.clock_gettime(Process::CLOCK_MONOTONIC) + seconds
  until (result = yield)
    return nil if Process.clock_gettime(Process::CLOCK_MONOTONIC) > limit
    sleep 0.1
  end
  result
end

booted = wait_for(45) { File.read("/tmp/server.log").include?("This is Sonic Pi") || File.read("/tmp/server.log") =~ /Sonic Pi Server successfully booted/ }
unless booted
  puts File.read("/tmp/server.log").lines.last(40), File.read("/tmp/jack.log").lines.last(10)
  abort "Sonic Pi did not boot"
end

client = SonicPi::OSC::UDPClient.new("127.0.0.1", 4557)
click = "synth :beep, note: 100, attack: 0, release: 0.02, amp: 2; sleep #{LEAD_IN}\n"
File.write("/tmp/song.rb", click + source)
File.write("/tmp/trace", "")
client.send("/start-recording", "studio")
sleep 1
client.send("/run-code", "studio", "__spider_eval(File.read('/tmp/song.rb', encoding: 'utf-8'), {workspace: 'song'})")

failure = nil
finished = false
started = Process.clock_gettime(Process::CLOCK_MONOTONIC)
until finished || Process.clock_gettime(Process::CLOCK_MONOTONIC) - started > length + LEAD_IN + 4
  sleep 0.1
  until events.empty?
    address, args = events.pop
    failure = args if ["/error", "/syntax_error"].include?(address)
  end
  break if failure
end
abort "#{song_path}: #{CGI.unescapeHTML(failure[1])}" if failure

client.send("/stop-recording", "studio")
glitches = File.read("/tmp/server.log").scan(/^late /).size + File.read("/tmp/jack.log").scan(/xrun/i).size
sleep 1
client.send("/save-recording", "studio", "/tmp/raw.wav")
wait_for(15) { File.exist?("/tmp/raw.wav") && File.size("/tmp/raw.wav") > 1000 } or abort "no recording"
sleep 1

if glitches > 0
  warn "#{song_path}: #{glitches} audio glitches, the machine is too busy"
  exit GLITCHED
end

pcm = IO.popen(["ffmpeg", "-v", "error", "-i", "/tmp/raw.wav", "-t", "8", "-ac", "1", "-f", "s16le", "-"], "rb", &:read).unpack("s<*")
onset = pcm.index { |s| s.abs > 1500 } or abort "#{song_path}: silent recording"
from = onset.to_f / RATE + LEAD_IN

trace = File.readlines("/tmp/trace").map { |l| t, line = l.split; [t.to_f, line.to_i] }
origin = trace.first[0]
lines = trace.drop(1).map { |t, line| [((t - origin - LEAD_IN) * 1000).round, line] }
             .select { |ms, _| ms.between?(0, length * 1000) }.uniq.sort

FileUtils.mkdir_p(out_dir)
audio = File.join(out_dir, "#{slug}.ogg")
filter = "loudnorm=I=-16:TP=-1.5:LRA=11,afade=t=out:st=#{length - FADE}:d=#{FADE}"
system("ffmpeg", "-v", "error", "-y", "-ss", from.to_s, "-t", length.to_s, "-i", "/tmp/raw.wav",
       "-af", filter, "-ar", RATE.to_s, "-c:a", "libvorbis", "-q:a", "5", audio) or abort "encode failed"
File.write(File.join(out_dir, "#{slug}.json"), JSON.generate(
  slug: slug, title: meta["title"], artist: meta["artist"], style: meta["style"],
  length_ms: (length * 1000).round, source: source, lines: lines
))
owner = File.stat(song_path)
File.chown(owner.uid, owner.gid, out_dir, audio, audio.sub(/ogg$/, "json"))
puts "#{slug}: #{length}s, #{lines.size} notes on #{lines.map(&:last).uniq.size} lines, onset at #{onset.to_f / RATE}s"
