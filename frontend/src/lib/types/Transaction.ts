interface Transaction {
  id: number;
  amount: number;
  booking_date: string;
  payee: string;
  payer: string;
  purpose: string;
  tags?: string[];
  category?: string;
}
