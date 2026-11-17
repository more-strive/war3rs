
void FUN_6f4c15c0(void)

{
  int in_ECX;
  undefined4 local_14;
  undefined4 uStack_10;
  undefined4 local_c;
  undefined1 local_8 [4];
  
  FUN_6f0527b0();
  (*(code *)**(undefined4 **)(in_ECX + 0x20))(local_8,0);
  FUN_6f0527b0();
  (*(code *)**(undefined4 **)(in_ECX + 0x28))(&stack0x00000004,0);
  FUN_6f0527b0();
  (*(code *)**(undefined4 **)(in_ECX + 0x30))(&stack0x00000004,0);
  uStack_10 = 0xffffffff;
  local_14 = 0xffffffff;
  local_c = 0;
  FUN_6f04d4f0(&local_14);
  FUN_6f04d4f0(&uStack_10);
  FUN_6f04d4c0(&local_c);
  *(ulonglong *)(in_ECX + 0x38) = CONCAT44(uStack_10,local_14);
  *(undefined4 *)(in_ECX + 0x40) = local_c;
  uStack_10 = 0xffffffff;
  local_14 = 0xffffffff;
  local_c = 0;
  FUN_6f04d4f0(&local_14);
  FUN_6f04d4f0(&uStack_10);
  FUN_6f04d4c0(&local_c);
  *(ulonglong *)(in_ECX + 0x44) = CONCAT44(uStack_10,local_14);
  *(undefined4 *)(in_ECX + 0x4c) = local_c;
  return;
}

