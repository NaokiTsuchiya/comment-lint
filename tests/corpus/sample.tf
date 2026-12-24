# tflint-ignore: terraform_unused_declarations
variable "region" {
  type    = string
  default = "ap-northeast-1" # Tokyo
}

/* A block comment. */
resource "aws_s3_bucket" "logs" {
  bucket = "logs-${var.region}" # per region
  // do not shorten: audits need a year
  // of logs
  // in this bucket
  lifecycle_days = 365 # days
  tags = {
    Name = "logs" # shown in the console
    Note = "# not a comment"
  }
  count = var.enabled ? 1 : 0 # toggle

  policy = <<-EOT
    # inside a heredoc
    // also inside
  EOT
}

#trivy:ignore:AVD-AWS-0089
resource "aws_s3_bucket" "tmp" {} # previously "scratch"
