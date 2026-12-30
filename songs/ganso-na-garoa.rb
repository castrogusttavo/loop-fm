# title: Ganso na Garoa
# artist: castrogusttavo
# style: lofi
# length: 98

use_bpm 74
use_random_seed 11

late = 0.08
changes = [chord(:d3, :m7), chord(:g3, :dom7), chord(:bb2, :major7), chord(:a2, '7')]
roots = [:d2, :g1, :bb1, :a1]

define :keys do |notes|
  use_synth :fm
  with_fx :lpf, cutoff: 82 do
    notes.each do |n|
      play n + 12, attack: 0.02, sustain: 1.2, release: 2, divisor: 2, depth: 0.8, amp: 0.28
      sleep 0.04
    end
  end
end

live_loop :rain do
  sample :vinyl_hiss, amp: 0.35
  sleep sample_duration(:vinyl_hiss)
end

live_loop :chords do
  changes.each do |notes|
    keys notes
    sleep 2.5 - notes.length * 0.04
    keys notes.drop(1)
    sleep 1.5 - (notes.length - 1) * 0.04
  end
end

live_loop :bass, delay: 16 do
  use_synth :sine
  roots.each do |root|
    play root, sustain: 0.8, release: 0.5, amp: 0.55
    sleep 1.5 + late
    play root, release: 0.4, amp: 0.4
    sleep 1 - late
    play root + 7, sustain: 0.4, release: 0.4, amp: 0.45
    sleep 1.5
  end
end

live_loop :kick, delay: 16 do
  sample :bd_fat, amp: 1.6, cutoff: 95
  sleep 1.5 + late
  sample :bd_fat, amp: 1.1, cutoff: 90
  sleep 1 - late
  sample :bd_fat, amp: 1.3, cutoff: 95 if one_in(2)
  sleep 1.5
end

live_loop :snare, delay: 17 do
  sample :sn_dolf, amp: 0.7, rate: 0.85, cutoff: 105
  sleep 2
end

live_loop :hats, delay: 24 do
  sample :drum_cymbal_closed, amp: 0.4, cutoff: 115
  sleep 0.5 + late
  sample :drum_cymbal_closed, amp: rrand(0.15, 0.28), cutoff: 110
  sleep 0.5 - late
end

with_fx :reverb, room: 0.8, mix: 0.45 do
  with_fx :slicer, phase: 0.25, wave: 3, amp_min: 0.45, mix: 0.7 do
    live_loop :guitar, delay: 32 do
      use_synth :pluck
      use_synth_defaults coef: 0.35, amp: 1.5
      scale(:d4, :minor_pentatonic).pick(3).each do |n|
        play n - 0.15, release: 2
        sleep [0.5, 0.75, 1].choose + late
        play n + 0.1, release: 1.5, amp: 0.6 if one_in(3)
      end
      sync :chords if one_in(4)
      sleep [1, 1.5, 2].choose
    end
  end
end

live_loop :voice, delay: 64 do
  use_synth :hollow
  play [:a4, :c5, :d5, :f5].choose, attack: 1, sustain: 1, release: 3, amp: 0.7
  sleep 8
end
