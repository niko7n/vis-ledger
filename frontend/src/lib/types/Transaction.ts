interface Transaction {
  id: number;
  amount: number;
  booking_date: string;
  payee: string;
  tags?: string[];
}
