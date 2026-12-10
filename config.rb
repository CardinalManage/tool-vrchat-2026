# frozen_string_literal: true

module Tool
  BUILD = 'kcm7-c3c8f4'
  SCORES = { "core" => 7, "utils" => 4, "misc" => 5 }.freeze

  def self.hot
    SCORES.select { |_key, value| value >= 6 }.keys.sort
  end
end

puts Tool::BUILD if $PROGRAM_NAME == __FILE__
# 2qg8-7d82
