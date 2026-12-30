# title: Posto 24 Horas
# artist: castrogusttavo
# style: classic rock
# length: 88

use_bpm 126
use_random_seed 24

define :power do |root, hold, amp = 1|
  play_chord [root, root + 7, root + 12], sustain: hold * 0.7, release: hold * 0.3, amp: amp
end

define :riff do |ending|
  power :a2, 0.75
  sleep 1
  power :a2, 0.25, 0.7
  sleep 0.5
  power :c3, 0.5
  sleep 0.5
  power :d3, 1
  sleep 1
  power :c3, 0.5
  sleep 0.5
  power ending, 0.5
  sleep 0.5
end

define :strum do |root|
  power root, 1.5
  sleep 1.5
  power root, 0.5, 0.7
  sleep 1
  power root, 1.5
  sleep 1.5
end

define :groove do |bars, crash = true|
  sample :drum_splash_hard, amp: 0.5 if crash
  bars.times do
    in_thread do
      8.times do |i|
        sample :drum_cymbal_closed, amp: i.even? ? 0.5 : 0.3
        sleep 0.5
      end
    end
    sample :drum_heavy_kick, amp: 1.6
    sleep 1
    sample :drum_snare_hard, amp: 1.1
    sleep 0.5
    sample :drum_heavy_kick, amp: 1.2
    sleep 0.5
    sample :drum_heavy_kick, amp: 1.5
    sleep 1
    sample :drum_snare_hard, amp: 1.1
    sleep 1
  end
end

define :fill do
  4.times { sample :drum_snare_hard, amp: 0.8; sleep 0.25 }
  4.times { sample :drum_tom_hi_hard, amp: 0.9; sleep 0.25 }
  4.times { sample :drum_tom_mid_hard, amp: 0.9; sleep 0.25 }
  4.times { sample :drum_tom_lo_hard, amp: 1; sleep 0.25 }
end

define :walk do |root|
  use_synth :fm
  [0, 0, 7, 12, 10, 7, 5, 3].each do |step|
    play root + step, release: 0.45, divisor: 1, depth: 1.5, amp: 0.65
    sleep 0.5
  end
end

define :organ do |notes|
  use_synth :blade
  play_chord notes, attack: 0.1, sustain: 3.4, release: 0.5, amp: 0.5, vibrato_rate: 6
  sleep 4
end

chorus = [:a2, :g2, :d3, :a2]

in_thread name: :guitar do
  with_fx :level, amp: 0.34 do
    with_fx :lpf, cutoff: 100 do
      with_fx :distortion, distort: 0.8 do
        use_synth :saw
        use_synth_defaults cutoff: 95
        8.times { |i| riff(i.odd? ? :g2 : :a2) }
        8.times { |i| riff(i.odd? ? :g2 : :a2) }
        2.times { chorus.each { |root| strum root } }
        4.times { |i| riff(i.odd? ? :g2 : :a2) }
        2.times { chorus.each { |root| strum root } }
        2.times { chorus.each { |root| strum root } }
        power :a2, 6
      end
    end
  end
end

in_thread name: :drums do
  sleep 12
  fill
  groove 4
  groove 7
  fill
  groove 4
  groove 4
  groove 3
  fill
  groove 4
  groove 4
  groove 4
  groove 3
  fill
  sample :drum_splash_hard, amp: 0.9
  sample :drum_heavy_kick, amp: 1.8
end

in_thread name: :bass do
  sleep 16
  12.times { walk :a1 }
  2.times { chorus.each { |root| walk root - 12 } }
  4.times { walk :a1 }
  4.times { chorus.each { |root| walk root - 12 } }
  play :a1, sustain: 4, release: 2
end

in_thread name: :organ do
  with_fx :reverb, room: 0.7 do
    sleep 64
    2.times do
      organ [:a3, :cs4, :e4]
      organ [:g3, :b3, :d4]
      organ [:fs3, :a3, :d4]
      organ [:a3, :cs4, :e4]
    end
    sleep 16
    4.times do
      organ [:a3, :cs4, :e4]
      organ [:g3, :b3, :d4]
      organ [:fs3, :a3, :d4]
      organ [:a3, :cs4, :e4]
    end
  end
end

in_thread name: :solo do
  sleep 112
  with_fx :echo, phase: 0.75, decay: 3, mix: 0.3 do
    with_fx :distortion, distort: 0.6, amp: 0.28 do
      use_synth :prophet
      phrase = [[:a4, 1], [:c5, 0.5], [:d5, 1.5], [:e5, 1],
                [:g5, 0.5], [:e5, 0.5], [:d5, 1], [:c5, 0.5], [:a4, 1.5],
                [:d5, 0.75], [:e5, 0.25], [:fs5, 1], [:e5, 0.5], [:d5, 1.5],
                [:e5, 0.5], [:c5, 0.5], [:a4, 3]]
      4.times do |turn|
        lift = turn == 3 ? 12 : 0
        phrase.each do |note, hold|
          play note(note) + lift, sustain: hold * 0.6, release: hold * 0.4, cutoff: 105
          sleep hold
        end
      end
    end
  end
end
