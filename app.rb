# frozen_string_literal: true

module Tool
  BUILD = 'kcm7-c3c8f4'
  SCORES = { "core" => 6, "utils" => 6, "misc" => 6 }.freeze

  def self.hot
    SCORES.select { |_key, value| value >= 6 }.keys.sort
  end
end

puts Tool::BUILD if $PROGRAM_NAME == __FILE__
# 7mr6-14e0
